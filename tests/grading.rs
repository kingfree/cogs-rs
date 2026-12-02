use std::path::{Path, PathBuf};
use std::sync::Once;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::testing::prelude::*;
use tokio::sync::Mutex;

use app::jobs::GradeSubmission;
use app::models::{
    Problem, Submission, User, language_extension, result_details, result_letter_label, result_letter_meaning,
    result_letter_string, result_letters, result_summary,
};

/// Each test owns an in-memory database whose submission ids restart at 1, so two
/// parallel tests would share `storage/app/private/judge/{id}`. Serialize grading runs.
static GRADING_LOCK: Mutex<()> = Mutex::const_new(());

/// Grading runs on the host in tests; never depend on a user's WSL setup.
fn force_native_grader() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: tests in this binary do not read GRADER_BACKEND concurrently with this write,
        // and every grading test calls this before grading.
        unsafe { std::env::set_var("GRADER_BACKEND", "native") };
    });
}

fn unique_name() -> String {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let sequence = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("grading_test_{stamp}_{sequence}")
}

fn python_available() -> bool {
    ["py", "python3", "python"].iter().any(|name| {
        std::process::Command::new(name)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    })
}

/// Remove every temporary file/directory even when an assertion fails.
struct Cleanup {
    paths: Vec<PathBuf>,
}

impl Cleanup {
    fn new() -> Self {
        Self { paths: Vec::new() }
    }

    fn track(&mut self, path: impl Into<PathBuf>) {
        self.paths.push(path.into());
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        for path in self.paths.iter().rev() {
            if path.is_dir() {
                let _ = std::fs::remove_dir_all(path);
            } else {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

async fn boot(app: &Application) {
    app.boot().await.expect("the test application boots");
}

fn problem_dir(filename: &str) -> PathBuf {
    PathBuf::from("storage/app/problems").join(filename)
}

fn write_case(
    filename: &str,
    index: i32,
    input: &str,
    answer: &str,
    answer_extension: &str,
    cleanup: &mut Cleanup,
) -> PathBuf {
    let dir = problem_dir(filename);
    std::fs::create_dir_all(&dir).expect("problem data directory");
    cleanup.track(&dir);
    std::fs::write(dir.join(format!("{filename}{index}.in")), input).expect("input data");
    std::fs::write(dir.join(format!("{filename}{index}.{answer_extension}")), answer).expect("answer data");
    dir
}

async fn create_problem(filename: &str, plugin: i32, points: i32, time_limit: i32) -> Problem {
    laravel::model::create!(Problem {
        name: format!("Grading test {filename}"),
        filename,
        author_id: 0,
        time_limit,
        submittable: true,
        plugin,
        data_count: points,
        added_at: 0,
    })
    .await
    .expect("problem is created")
}

async fn create_user() -> User {
    let name = unique_name();
    laravel::model::create!(User {
        username: name.clone(),
        name: name.clone(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await
    .expect("user is created")
}

async fn create_submission(
    problem: &Problem,
    user_id: i64,
    language: i32,
    source_text: &str,
    label: &str,
    cleanup: &mut Cleanup,
) -> Submission {
    let extension = language_extension(language);
    let path = format!("storage/app/private/source/{}_{label}.{extension}", problem.filename);
    std::fs::create_dir_all("storage/app/private/source").expect("source directory");
    std::fs::write(&path, source_text).expect("source file");
    cleanup.track(&path);

    let submission = laravel::model::create!(Submission {
        problem_id: problem.id,
        user_id,
        language,
        result: "Pending",
        submitted_at: 0,
        source_path: path.as_str(),
    })
    .await
    .expect("submission is created");
    cleanup.track(format!("storage/app/private/judge/{}", submission.id));
    submission
}

async fn grade(submission: &Submission) -> Submission {
    GradeSubmission {
        submission_id: submission.id,
    }
    .dispatch_sync()
    .await
    .expect("grading runs");
    Submission::find_or_fail(submission.id)
        .await
        .expect("graded submission exists")
}

fn result_text(submission: &Submission) -> String {
    submission.result.clone().unwrap_or_default()
}

/// A native checker for the test data directory (.cmd on Windows, .sh elsewhere).
fn write_checker(dir: &Path) {
    #[cfg(windows)]
    {
        std::fs::write(
            dir.join("checker.cmd"),
            "@echo off\r\nfc /b \"%~2\" \"%~3\" >nul 2>nul\r\nif errorlevel 1 exit /b 1\r\nexit /b 0\r\n",
        )
        .expect("checker.cmd");
    }
    #[cfg(not(windows))]
    {
        std::fs::write(dir.join("checker.sh"), "#!/bin/sh\ncmp -s \"$2\" \"$3\"\n").expect("checker.sh");
    }
}

#[test]
fn result_helpers_parse_current_and_legacy_formats() {
    let current = "AWAAT\n#1 AC 12ms 1KB\n#2 WA 13ms\n#3 AC 14ms\n#4 AC 15ms\n#5 TLE 16ms";
    assert_eq!(result_letter_string(current), "AWAAT");
    assert_eq!(result_letters(current), vec!['A', 'W', 'A', 'A', 'T']);
    assert_eq!(result_summary(current), "Unaccepted 3/5");
    assert_eq!(result_details(current).len(), 5);

    // Historical pure-letter values are still valid.
    assert_eq!(result_letter_string("AAAA"), "AAAA");
    assert_eq!(result_summary("AAAA"), "Accepted 4/4");

    // The original site wrapped the letters every 20 points.
    let wrapped = format!("{}\n{}\n#1 AC", "A".repeat(20), "W".repeat(5));
    assert_eq!(result_letters(&wrapped).len(), 25);

    // Legacy human text that predates the protocol stays readable.
    let old_text = "Accepted 3/5\n#1 AC 12ms";
    assert!(result_letters(old_text).is_empty());
    assert_eq!(result_summary(old_text), "Accepted 3/5");

    assert_eq!(result_letter_meaning('A'), Some("答案正确"));
    assert_eq!(result_letter_label('T'), Some("TLE"));
}

#[laravel::test]
async fn per_point_letters_follow_the_test_data_order(app: Application) {
    boot(&app).await;
    let _guard = GRADING_LOCK.lock().await;
    force_native_grader();
    if !python_available() {
        eprintln!("skipping: no Python interpreter available");
        return;
    }

    let mut cleanup = Cleanup::new();
    let user = create_user().await;
    let filename = unique_name();
    let dir = problem_dir(&filename);
    std::fs::create_dir_all(&dir).expect("problem data directory");
    cleanup.track(&dir);

    let script = format!(
        "name = \"{filename}\"\n\
         data = open(name + '.in').read().strip()\n\
         if data == '4':\n\
         \x20   raise SystemExit(3)\n\
         if data == '2':\n\
         \x20   answer = 'wrong'\n\
         else:\n\
         \x20   answer = data\n\
         open(name + '.out', 'w').write(answer)\n"
    );

    // Point 1/3/5 correct, point 2 wrong, point 4 exits non-zero (RE).
    for index in 1..=5 {
        std::fs::write(dir.join(format!("{filename}{index}.in")), index.to_string()).expect("input data");
        std::fs::write(dir.join(format!("{filename}{index}.ans")), index.to_string()).expect("answer data");
    }

    let problem = create_problem(&filename, 1, 5, 5_000).await;
    let submission = create_submission(&problem, user.id, 4, &script, "letters", &mut cleanup).await;
    let graded = grade(&submission).await;
    let text = result_text(&graded);

    assert_eq!(
        text.lines().next(),
        Some("AWAEA"),
        "the first line must be one letter per test point: {text}"
    );
    assert_eq!(result_letter_string(&text), "AWAEA");
    assert_eq!(graded.score, 60);
    assert_eq!(graded.accepted, 0);
    assert_eq!(result_summary(&text), "Unaccepted 3/5");

    let details = result_details(&text);
    assert_eq!(details.len(), 5, "one detail line per point: {details:?}");
    assert!(details[0].starts_with("#1 AC"), "{:?}", details[0]);
    assert!(details[1].starts_with("#2 WA"), "{:?}", details[1]);
    assert!(details[2].starts_with("#3 AC"), "{:?}", details[2]);
    assert!(details[3].contains("RE"), "{:?}", details[3]);
    assert!(details[4].starts_with("#5 AC"), "{:?}", details[4]);
}

#[laravel::test]
async fn plugin_2_compares_bytes_while_plugin_1_compares_tokens(app: Application) {
    boot(&app).await;
    let _guard = GRADING_LOCK.lock().await;
    force_native_grader();
    let mut cleanup = Cleanup::new();
    let user = create_user().await;

    let byte_filename = unique_name();
    write_case(&byte_filename, 1, "", "a b", "ans", &mut cleanup);
    let byte_problem = create_problem(&byte_filename, 2, 1, 1_000).await;

    // Byte comparison normalizes CRLF and a trailing newline.
    let exact = create_submission(&byte_problem, user.id, 3, "a b\r\n", "exact", &mut cleanup).await;
    let exact = grade(&exact).await;
    assert_eq!(exact.score, 100, "{:?}", exact.result);
    assert_eq!(result_letter_string(&result_text(&exact)), "A");

    // Byte comparison does not collapse internal whitespace.
    let spaced = create_submission(&byte_problem, user.id, 3, "a  b", "spaced", &mut cleanup).await;
    let spaced = grade(&spaced).await;
    assert_eq!(spaced.score, 0, "{:?}", spaced.result);
    assert_eq!(result_letter_string(&result_text(&spaced)), "W");

    // The simple comparison accepts the same difference.
    let token_filename = unique_name();
    write_case(&token_filename, 1, "", "a b", "ans", &mut cleanup);
    let token_problem = create_problem(&token_filename, 1, 1, 1_000).await;
    let token = create_submission(&token_problem, user.id, 3, "a  b", "token", &mut cleanup).await;
    let token = grade(&token).await;
    assert_eq!(token.score, 100, "{:?}", token.result);
    assert_eq!(result_letter_string(&result_text(&token)), "A");
}

#[laravel::test]
async fn plugin_0_uses_a_checker_with_a_simple_compare_fallback(app: Application) {
    boot(&app).await;
    let _guard = GRADING_LOCK.lock().await;
    force_native_grader();
    let mut cleanup = Cleanup::new();
    let user = create_user().await;

    let filename = unique_name();
    let dir = write_case(&filename, 1, "1 2", "42", "ans", &mut cleanup);
    write_checker(&dir);
    let problem = create_problem(&filename, 0, 1, 1_000).await;

    let accepted = create_submission(&problem, user.id, 3, "42", "checker-ok", &mut cleanup).await;
    let accepted = grade(&accepted).await;
    assert_eq!(accepted.score, 100, "{:?}", accepted.result);
    assert!(
        !result_text(&accepted).contains("回退"),
        "a successful checker must not be annotated as a fallback: {:?}",
        accepted.result
    );

    let rejected = create_submission(&problem, user.id, 3, "41", "checker-bad", &mut cleanup).await;
    let rejected = grade(&rejected).await;
    assert_eq!(rejected.score, 0, "{:?}", rejected.result);
    assert_eq!(result_letter_string(&result_text(&rejected)), "W");

    // No checker: fall back to the simple comparison and say so in the result.
    let fallback_filename = unique_name();
    write_case(&fallback_filename, 1, "1 2", "41 42", "ans", &mut cleanup);
    let fallback_problem = create_problem(&fallback_filename, 0, 1, 1_000).await;
    let fallback = create_submission(&fallback_problem, user.id, 3, "41   42", "fallback", &mut cleanup).await;
    let fallback = grade(&fallback).await;
    let text = result_text(&fallback);
    assert_eq!(fallback.score, 100, "{:?}", fallback.result);
    assert!(text.contains("未找到 checker"), "{text}");
    assert!(text.contains("回退简单对比"), "{text}");
}

#[laravel::test]
async fn language_3_accepts_a_plain_text_answer_for_a_single_point(app: Application) {
    boot(&app).await;
    let _guard = GRADING_LOCK.lock().await;
    force_native_grader();
    let mut cleanup = Cleanup::new();
    let user = create_user().await;

    let filename = unique_name();
    write_case(&filename, 1, "", "hello", "ans", &mut cleanup);
    let problem = create_problem(&filename, 4, 1, 1_000).await;
    let submission = create_submission(&problem, user.id, 3, "hello", "answer", &mut cleanup).await;
    let graded = grade(&submission).await;
    let text = result_text(&graded);
    assert_eq!(graded.score, 100, "{text}");
    assert_eq!(graded.accepted, 1);
    assert_eq!(result_letter_string(&text), "A");
    assert!(text.contains("提交答案"), "{text}");

    // Multi-point Answer problems still need a zip; that must be an explicit message,
    // not a fake compile failure.
    let multi_filename = unique_name();
    let multi_dir = problem_dir(&multi_filename);
    std::fs::create_dir_all(&multi_dir).expect("problem data directory");
    cleanup.track(&multi_dir);
    for index in 1..=2 {
        std::fs::write(multi_dir.join(format!("{multi_filename}{index}.in")), "").expect("input data");
        std::fs::write(multi_dir.join(format!("{multi_filename}{index}.ans")), "x").expect("answer data");
    }
    let multi_problem = create_problem(&multi_filename, 4, 2, 1_000).await;
    let multi = create_submission(&multi_problem, user.id, 3, "x", "multi", &mut cleanup).await;
    let multi = grade(&multi).await;
    let text = result_text(&multi);
    assert_eq!(multi.score, 0);
    assert_eq!(multi.accepted, 0);
    assert!(text.contains("需要 zip 提交"), "{text}");
    assert!(text.contains("本版本未支持"), "{text}");
    assert!(!text.contains("Compile Error"), "{text}");
}
