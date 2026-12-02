use std::path::{Path, PathBuf};
use std::time::Duration;

use laravel::model::update;
use laravel::process::{Process, ProcessTimedOut};
use laravel::queue::{Queueable, job};
use tokio::fs;

use crate::jobs::checker;
use crate::jobs::compare::outputs_match;
use crate::jobs::sandbox::{self, SandboxLimits};
use crate::jobs::toolchain;
use crate::models::{ContestRound, ContestScore, Problem, Submission, language_extension};

#[derive(Queueable)]
pub struct GradeSubmission {
    pub submission_id: i64,
}

/// The graded outcome of one submission, ready to be stored on the submission row.
pub struct GradeOutcome {
    pub result: String,
    pub score: i32,
    pub runtime: i32,
    pub memory: i32,
    pub accepted: i32,
}

#[job]
impl GradeSubmission {
    async fn handle(self) -> laravel::Result<()> {
        let Some(mut submission) = Submission::find(self.submission_id).await? else {
            return Ok(());
        };

        update!(submission {
            result: "Judging",
            score: 0,
            accepted: 0,
        })
        .await?;

        let problem = Problem::find_or_fail(submission.problem_id).await?;
        let outcome = evaluate(&problem, &submission).await;

        update!(submission {
            result: outcome.result.as_str(),
            score: outcome.score,
            runtime: outcome.runtime,
            memory: outcome.memory,
            accepted: outcome.accepted,
        })
        .await?;

        sync_contest_scores(&submission).await?;

        if outcome.accepted == 1 {
            let solved = Submission::query()
                .filter(
                    Submission::user_id.eq(submission.user_id)
                        & Submission::problem_id.eq(submission.problem_id)
                        & Submission::accepted.eq(1)
                        & Submission::id.ne(submission.id),
                )
                .exists()
                .await?;

            if !solved {
                if let Some(user_id) = submission.user_id
                    && let Some(mut user) = crate::models::User::find(user_id).await?
                {
                    update!(user {
                        accepted: user.accepted + 1,
                        grade: user.grade + 3,
                    })
                    .await?;
                }

                let mut problem = problem;
                update!(problem {
                    accept_count: problem.accept_count + 1,
                    last_ac_user_id: i32::try_from(submission.user_id.unwrap_or_default()).unwrap_or_default(),
                })
                .await?;
            }
        }

        Ok(())
    }
}

/// Grade one submission without touching the database.
///
/// Kept public so tests and future console commands can exercise the whole pipeline
/// (letters, plugins, answer submissions) without going through the queue.
pub async fn evaluate(problem: &Problem, submission: &Submission) -> GradeOutcome {
    match grade(problem, submission).await {
        Ok((result, score, runtime, memory, accepted)) => GradeOutcome {
            result,
            score,
            runtime,
            memory,
            accepted,
        },
        Err(GradeFailure::Compile(message)) => GradeOutcome {
            // C = 编译错误, the first letter of the COGS result protocol.
            result: format!("C\nCompile Error\n{message}"),
            score: 0,
            runtime: 0,
            memory: 0,
            accepted: 0,
        },
        Err(GradeFailure::NoSource) => GradeOutcome {
            // N = 没有源代码.
            result: "N\nNo Source Code\n未找到源代码文件（source_path 为空或不可读）。".into(),
            score: 0,
            runtime: 0,
            memory: 0,
            accepted: 0,
        },
        Err(GradeFailure::System(message)) => GradeOutcome {
            result: format!("System Error\n{message}"),
            score: 0,
            runtime: 0,
            memory: 0,
            accepted: 0,
        },
    }
}

type GradeReport = (String, i32, i32, i32, i32);

enum GradeFailure {
    Compile(String),
    NoSource,
    System(String),
}

/// One test point: its contents plus the paths a checker needs.
struct TestCase {
    input: String,
    expected: Option<String>,
    input_path: PathBuf,
    answer_path: Option<PathBuf>,
}

struct CaseComparison {
    passed: bool,
    note: Option<String>,
}

async fn grade(problem: &Problem, submission: &Submission) -> Result<GradeReport, GradeFailure> {
    let source = submission.source_path.as_deref().ok_or(GradeFailure::NoSource)?;
    let work = PathBuf::from(format!("storage/app/private/judge/{}", submission.id));
    fs::create_dir_all(&work)
        .await
        .map_err(|error| GradeFailure::System(error.to_string()))?;
    fs::create_dir_all(work.join("tmp"))
        .await
        .map_err(|error| GradeFailure::System(error.to_string()))?;
    let work = fs::canonicalize(&work)
        .await
        .map_err(|error| GradeFailure::System(error.to_string()))?;

    let cases = load_cases(&problem.filename)
        .await
        .map_err(|error| GradeFailure::System(error.to_string()))?;
    if cases.is_empty() {
        return Ok((
            format!(
                "D\nNo Testdata\n未找到测试数据。将样例放到 storage/app/problems/{}/ 后重测。",
                problem.filename
            ),
            0,
            0,
            0,
            0,
        ));
    }

    // Language 3 is an answer submission: the source file contains the answer text,
    // so it is never compiled. The zip form is not supported yet; multi-point
    // answer problems get an explicit message instead of a fake compile failure.
    if submission.language == 3 {
        return grade_answer(problem, Path::new(source), &work, &cases).await;
    }

    if fs::metadata(source).await.is_err() {
        return Err(GradeFailure::NoSource);
    }
    let ext = language_extension(submission.language);
    let src_path = work.join(format!("{}.{}", problem.filename, ext));
    fs::copy(source, &src_path)
        .await
        .map_err(|error| GradeFailure::System(error.to_string()))?;

    let executable = compile(submission.language, &src_path, &work, &problem.filename).await?;

    let time_limit = Duration::from_millis(u64::try_from(problem.time_limit.max(1)).unwrap_or(1000));
    let memory_bytes = problem
        .memory_limit
        .filter(|mb| *mb > 0)
        .map(|mb| u64::from(mb as u32).saturating_mul(1024 * 1024));
    let limits = SandboxLimits {
        wall_time: time_limit,
        memory_bytes,
    };

    let mut letters = Vec::with_capacity(cases.len());
    let mut details = Vec::with_capacity(cases.len());
    let mut passed = 0i32;
    let mut total_runtime = 0i32;
    let mut peak_memory = 0u64;

    for (index, case) in cases.iter().enumerate() {
        let case_no = index as i32 + 1;
        let Some(expected) = case.expected.as_deref() else {
            letters.push('D');
            details.push(format!("#{case_no} D 没有测试点答案"));
            continue;
        };

        let input_file = work.join(format!("{}.in", problem.filename));
        let output_file = work.join(format!("{}.out", problem.filename));
        fs::write(&input_file, case.input.as_bytes())
            .await
            .map_err(|error| GradeFailure::System(error.to_string()))?;
        let _ = fs::remove_file(&output_file).await;

        let argv = run_argv(submission.language, &executable, &src_path);
        let run = if crate::jobs::wsl::enabled() {
            tokio::task::spawn_blocking({
                let argv = argv.clone();
                let work = work.clone();
                let limits = limits.clone();
                move || crate::jobs::wsl::run(&argv, &work, &limits)
            })
            .await
            .map_err(|error| GradeFailure::System(error.to_string()))?
            .map_err(|error| GradeFailure::System(error.to_string()))?
        } else {
            sandbox::run(&argv, &work, &limits)
                .await
                .map_err(|error| GradeFailure::System(error.to_string()))?
        };

        let elapsed = i32::try_from(run.wall_time.as_millis()).unwrap_or(i32::MAX);
        total_runtime += elapsed;
        peak_memory = peak_memory.max(run.peak_memory_bytes);
        let mem_kb = run.peak_memory_bytes.div_ceil(1024);

        if run.timed_out {
            letters.push('T');
            details.push(format!("#{case_no} TLE {elapsed}ms"));
            continue;
        }
        if run.memory_exceeded {
            letters.push('M');
            details.push(format!("#{case_no} MLE {elapsed}ms {mem_kb}KB"));
            continue;
        }
        if run.exit_code != Some(0) {
            letters.push('E');
            details.push(format!(
                "#{case_no} RE exit={} {elapsed}ms",
                run.exit_code
                    .map(|code| format!("{code}"))
                    .unwrap_or_else(|| "unknown".into())
            ));
            continue;
        }

        if fs::metadata(&output_file).await.is_err() {
            letters.push('R');
            details.push(format!("#{case_no} R 没有输出文件 {elapsed}ms"));
            continue;
        }
        let output = fs::read_to_string(&output_file).await.unwrap_or_default();
        let comparison = compare_case(problem.plugin, case, &output_file, &output, expected).await;
        if comparison.passed {
            letters.push('A');
            passed += 1;
            details.push(format!(
                "#{case_no} AC {elapsed}ms {mem_kb}KB{}",
                note_suffix(&comparison)
            ));
        } else {
            letters.push('W');
            details.push(format!("#{case_no} WA {elapsed}ms{}", note_suffix(&comparison)));
        }
    }

    let total = i32::try_from(cases.len()).unwrap_or(0);
    let score = if total == 0 { 0 } else { passed * 100 / total };
    let accepted = i32::from(passed == total);
    let result = format_result(&letters, &details);
    let memory_kb = i32::try_from(peak_memory.div_ceil(1024)).unwrap_or(i32::MAX);

    Ok((result, score, total_runtime, memory_kb, accepted))
}

/// Grade a language 3 (Answer) submission without compiling.
async fn grade_answer(
    problem: &Problem,
    source: &Path,
    work: &Path,
    cases: &[TestCase],
) -> Result<GradeReport, GradeFailure> {
    if cases.len() > 1 {
        return Ok((answer_zip_required(cases.len()), 0, 0, 0, 0));
    }
    let Some(case) = cases.first() else {
        return Ok(("D\nNo Testdata".into(), 0, 0, 0, 0));
    };
    let answer = match fs::read_to_string(source).await {
        Ok(text) => text,
        Err(_) => {
            return Ok((
                "Answer Submission\n需要 zip 提交，本版本未支持（本版本仅支持单测试点纯文本答案）。".into(),
                0,
                0,
                0,
                0,
            ));
        }
    };
    let Some(expected) = case.expected.as_deref() else {
        return Ok(("D\n#1 D 没有测试点答案".into(), 0, 0, 0, 0));
    };

    let output_file = work.join(format!("{}.out", problem.filename));
    fs::write(&output_file, answer.as_bytes())
        .await
        .map_err(|error| GradeFailure::System(error.to_string()))?;

    let comparison = compare_case(problem.plugin, case, &output_file, &answer, expected).await;
    let letter = if comparison.passed { 'A' } else { 'W' };
    let status = if comparison.passed { "AC" } else { "WA" };
    let mut detail = format!("#1 {status} 提交答案 0ms");
    if let Some(note) = &comparison.note {
        detail.push_str(&format!(" ({note})"));
    }
    let score = if comparison.passed { 100 } else { 0 };

    Ok((format!("{letter}\n{detail}"), score, 0, 0, i32::from(comparison.passed)))
}

fn answer_zip_required(points: usize) -> String {
    format!(
        "Answer Submission\n需要 zip 提交，本版本未支持（本题有 {points} 个测试点；language 3 / Answer 目前只支持单测试点纯文本答案）。"
    )
}

fn note_suffix(comparison: &CaseComparison) -> String {
    match &comparison.note {
        Some(note) => format!(" ({note})"),
        None => String::new(),
    }
}

/// Compare one test point, honouring the COGS plugin ids:
///
/// * 0 / 3 - checker (SPJ) with the simple comparison as a documented fallback
/// * 1 / 4 - token (simple) comparison
/// * 2     - byte comparison
async fn compare_case(
    plugin: i32,
    case: &TestCase,
    output_path: &Path,
    output: &str,
    expected: &str,
) -> CaseComparison {
    if matches!(plugin, 0 | 3) {
        let Some(data_dir) = case.input_path.parent() else {
            return CaseComparison {
                passed: outputs_match(1, output, expected),
                note: Some("未找到 checker，回退简单对比".into()),
            };
        };
        let Some(found) = checker::find(data_dir) else {
            return CaseComparison {
                passed: outputs_match(1, output, expected),
                note: Some("未找到 checker，回退简单对比".into()),
            };
        };
        let Some(answer_path) = case.answer_path.as_deref() else {
            return CaseComparison {
                passed: outputs_match(1, output, expected),
                note: Some("未找到答案文件，回退简单对比".into()),
            };
        };
        let workdir = output_path.parent().unwrap_or(data_dir);
        return match checker::run(&found, workdir, &case.input_path, output_path, answer_path).await {
            Ok(passed) => CaseComparison { passed, note: None },
            Err(error) => CaseComparison {
                passed: outputs_match(1, output, expected),
                note: Some(format!("{} {error}，回退简单对比", found.label())),
            },
        };
    }

    CaseComparison {
        passed: outputs_match(plugin, output, expected),
        note: None,
    }
}

/// The stored result starts with one letter per test point (wrapped every 20 points,
/// like the original site), followed by the human-readable per-point lines.
fn format_result(letters: &[char], details: &[String]) -> String {
    let mut block = String::new();
    for (index, letter) in letters.iter().enumerate() {
        if index > 0 && index % 20 == 0 {
            block.push('\n');
        }
        block.push(*letter);
    }

    if block.is_empty() {
        details.join("\n")
    } else if details.is_empty() {
        block
    } else {
        format!("{block}\n{}", details.join("\n"))
    }
}

fn run_argv(language: i32, executable: &str, src_path: &Path) -> Vec<String> {
    if language == 4 {
        let mut argv = vec![executable.to_string()];
        let stem = Path::new(executable)
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if stem.eq_ignore_ascii_case("py") {
            argv.push("-3".into());
        }
        let script = if crate::jobs::wsl::enabled() {
            src_path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| src_path.to_string_lossy().into_owned())
        } else {
            src_path.to_string_lossy().into_owned()
        };
        argv.push(script);
        argv
    } else {
        vec![executable.to_string()]
    }
}

async fn compile(language: i32, src: &Path, work: &Path, filename: &str) -> Result<String, GradeFailure> {
    if crate::jobs::wsl::enabled() {
        let src = src.to_path_buf();
        let work = work.to_path_buf();
        let filename = filename.to_string();
        return tokio::task::spawn_blocking(move || crate::jobs::wsl::compile(language, &src, &work, &filename))
            .await
            .map_err(|error| GradeFailure::System(error.to_string()))?
            .map_err(GradeFailure::Compile);
    }

    if language == 4 {
        return toolchain::find_python().map_err(GradeFailure::Compile);
    }
    if language == 3 {
        return Err(GradeFailure::Compile(
            "Answer / zip 提交不参与编译（内部错误：language 3 应在 grade_answer 中处理）。".into(),
        ));
    }

    let exe = work.join(if cfg!(windows) {
        format!("{filename}.exe")
    } else {
        filename.to_string()
    });
    let exe_s = exe.to_string_lossy().into_owned();
    let src_s = src.to_string_lossy().into_owned();

    let mut command = match language {
        1 => {
            let gcc = toolchain::find_binary("gcc").map_err(GradeFailure::Compile)?;
            Process::new([&gcc, "-O2", "-o", &exe_s, &src_s])
        }
        2 => {
            let gxx = toolchain::find_binary("g++").map_err(GradeFailure::Compile)?;
            Process::new([&gxx, "-O2", "-std=c++17", "-o", &exe_s, &src_s])
        }
        0 => {
            let fpc = toolchain::find_binary("fpc").map_err(GradeFailure::Compile)?;
            Process::new([&fpc, "-O2", &src_s])
        }
        other => {
            return Err(GradeFailure::Compile(format!("unsupported language {other}")));
        }
    };

    for (key, value) in compiler_env() {
        command = command.env(key, value);
    }

    let result = command
        .path(work)
        .without_inheriting_env()
        .timeout(Duration::from_secs(20))
        .run()
        .await
        .map_err(|error| {
            if error.is::<ProcessTimedOut>() {
                GradeFailure::Compile("compiler timed out".into())
            } else {
                GradeFailure::Compile(error.to_string())
            }
        })?;

    if result.failed() {
        let stderr = result.error_output();
        let stdout = result.output();
        let text = if stderr.trim().is_empty() { stdout } else { stderr };
        return Err(GradeFailure::Compile(text.chars().take(2000).collect::<String>()));
    }

    Ok(exe_s)
}

fn compiler_env() -> Vec<(String, String)> {
    [
        "PATH",
        "PATHEXT",
        "SYSTEMROOT",
        "SYSTEMDRIVE",
        "WINDIR",
        "TEMP",
        "TMP",
        "TMPDIR",
        "INCLUDE",
        "LIB",
        "LIBRARY_PATH",
        "C_INCLUDE_PATH",
        "CPLUS_INCLUDE_PATH",
        "COMSPEC",
    ]
    .into_iter()
    .filter_map(|key| std::env::var(key).ok().map(|value| (key.to_string(), value)))
    .collect()
}

async fn load_cases(filename: &str) -> laravel::Result<Vec<TestCase>> {
    let dir = PathBuf::from(format!("storage/app/problems/{filename}"));
    let mut cases = Vec::new();
    if fs::metadata(&dir).await.is_err() {
        return Ok(cases);
    }
    let dir = fs::canonicalize(&dir).await.unwrap_or(dir);

    let mut entries = fs::read_dir(&dir).await?;
    let mut inputs = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if name.ends_with(".in") {
            inputs.push((case_order(filename, name), path));
        }
    }
    inputs.sort_by(|a, b| a.0.cmp(&b.0));

    for (_, path) in inputs {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let Some(stem) = name.strip_suffix(".in") else {
            continue;
        };
        let input = fs::read_to_string(&path).await?;
        let out_path = dir.join(format!("{stem}.out"));
        let ans_path = dir.join(format!("{stem}.ans"));
        let (answer_path, expected) = if fs::metadata(&out_path).await.is_ok() {
            let text = fs::read_to_string(&out_path).await.ok();
            (Some(out_path), text)
        } else if fs::metadata(&ans_path).await.is_ok() {
            let text = fs::read_to_string(&ans_path).await.ok();
            (Some(ans_path), text)
        } else {
            (None, None)
        };
        cases.push(TestCase {
            input,
            expected,
            input_path: path,
            answer_path,
        });
    }

    Ok(cases)
}

/// Sort test points by their numeric suffix (`{filename}{i}.in`), matching the
/// original grader's `for ($P=1; $P<=datacnt; $P++)` order instead of plain
/// lexicographic order (which would put 10 before 2).
fn case_order(filename: &str, name: &str) -> (i64, String) {
    let stem = name.strip_suffix(".in").unwrap_or(name);
    let suffix = stem.strip_prefix(filename).unwrap_or(stem);
    (suffix.parse().unwrap_or(i64::MAX), name.to_string())
}

async fn sync_contest_scores(submission: &Submission) -> laravel::Result<()> {
    let rows = ContestScore::query()
        .filter(ContestScore::user_id.eq(submission.user_id) & ContestScore::problem_id.eq(submission.problem_id))
        .get()
        .await?;

    for mut row in rows {
        let Some(round) = ContestRound::find(row.round_id).await? else {
            continue;
        };
        if submission.submitted_at < round.start_time {
            continue;
        }
        laravel::model::update!(row {
            score: submission.score,
            result: submission.result.as_deref(),
            runtime: submission.runtime,
            memory: submission.memory,
            language: submission.language,
        })
        .await?;
    }

    Ok(())
}
