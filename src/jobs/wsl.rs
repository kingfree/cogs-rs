use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::sandbox::{SandboxLimits, SandboxStatus};

pub fn enabled() -> bool {
    match std::env::var("GRADER_BACKEND") {
        Ok(value) if value.eq_ignore_ascii_case("windows") || value.eq_ignore_ascii_case("native") => false,
        Ok(value) if value.eq_ignore_ascii_case("wsl") => available(),
        _ => cfg!(windows) && available(),
    }
}

pub fn available() -> bool {
    Command::new("wsl.exe")
        .args(["-e", "true"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

pub fn to_wsl_path(path: &Path) -> laravel::Result<String> {
    let mut display = path.to_string_lossy().into_owned();
    if let Some(rest) = display.strip_prefix(r"\\?\") {
        display = rest.to_string();
    }
    let output = Command::new("wsl.exe")
        .arg("-e")
        .arg("wslpath")
        .arg("-a")
        .arg(&display)
        .output()
        .map_err(|error| laravel::Error::msg(format!("wslpath: {error}")))?;
    if !output.status.success() {
        return Err(laravel::Error::msg(format!(
            "wslpath failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let converted = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if converted.is_empty() {
        return Err(laravel::Error::msg("wslpath returned empty path"));
    }
    Ok(converted)
}

pub fn toolchain() -> String {
    bash(
        r#"printf 'gcc:%s\n' "$(command -v gcc || echo missing)"
printf 'g++:%s\n' "$(command -v g++ || echo missing)"
printf 'fpc:%s\n' "$(command -v fpc || echo missing)"
printf 'python3:%s\n' "$(command -v python3 || echo missing)"
python3 --version 2>/dev/null || true
g++ --version 2>/dev/null | head -1 || true"#,
        Duration::from_secs(8),
    )
    .map(|output| {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        format!("{}{stderr}", stdout.trim())
    })
    .unwrap_or_else(|error| format!("WSL 不可用：{error}"))
}

pub fn install_compilers() -> laravel::Result<String> {
    let output = bash(
        r#"export DEBIAN_FRONTEND=noninteractive
if sudo -n true 2>/dev/null; then
  sudo -n apt-get update -qq
  sudo -n apt-get install -y --no-install-recommends gcc g++ python3 fp-compiler || sudo -n apt-get install -y --no-install-recommends gcc g++ python3
else
  echo 'SUDO_PASSWORD_REQUIRED'
  command -v gcc; command -v g++; command -v python3; command -v fpc
  exit 2
fi
command -v gcc
command -v g++
command -v python3
command -v fpc || true"#,
        Duration::from_secs(180),
    )?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !output.status.success() && !text.contains("SUDO_PASSWORD_REQUIRED") {
        return Err(laravel::Error::msg(text.chars().take(2000).collect::<String>()));
    }
    Ok(text)
}

pub fn compile(language: i32, src: &Path, work: &Path, filename: &str) -> Result<String, String> {
    if language == 4 {
        return Ok("python3".into());
    }
    if language == 3 {
        return Err("Answer / zip 提交尚未实现自动评测。".into());
    }

    let work_wsl = to_wsl_path(work).map_err(|error| error.to_string())?;
    let src_wsl = to_wsl_path(src).map_err(|error| error.to_string())?;
    let src_q = sh_quote(&src_wsl);
    let work_q = sh_quote(&work_wsl);
    let out_q = sh_quote(filename);

    let script = match language {
        1 => format!("cd {work_q} && gcc -O2 -o {out_q} {src_q}"),
        2 => format!("cd {work_q} && g++ -O2 -std=c++17 -o {out_q} {src_q}"),
        0 => format!("cd {work_q} && fpc -O2 {src_q}"),
        other => return Err(format!("unsupported language {other}")),
    };

    let output = bash(&script, Duration::from_secs(25)).map_err(|error| error.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let text = if stderr.trim().is_empty() { stdout } else { stderr };
        return Err(text.chars().take(2000).collect());
    }

    Ok(format!("./{filename}"))
}

pub fn run(argv: &[String], workdir: &Path, limits: &SandboxLimits) -> laravel::Result<SandboxStatus> {
    if argv.is_empty() {
        return Err(laravel::Error::msg("wsl sandbox: empty command"));
    }

    let work_wsl = to_wsl_path(workdir)?;
    let work_q = sh_quote(&work_wsl);
    let cmd = argv.iter().map(|part| sh_quote(part)).collect::<Vec<_>>().join(" ");
    let secs = (limits.wall_time.as_secs_f64() + 0.05).max(0.05);
    let python = argv.first().is_some_and(|bin| bin.contains("python"));
    let ulimit = if python {
        String::new()
    } else if let Some(bytes) = limits.memory_bytes.filter(|value| *value > 0) {
        let kb = (bytes / 1024).max(32 * 1024);
        format!("ulimit -v {kb} || true\n")
    } else {
        String::new()
    };

    let script = format!(
        r#"set +e
cd {work_q} || exit 90
{ulimit}START=$(date +%s%N)
timeout --signal=KILL {secs:.3} {cmd} >/dev/null 2>/tmp/cogs-run.err
CODE=$?
END=$(date +%s%N)
echo COGS_CODE=$CODE
echo COGS_NS=$((END-START))
if [ -f /tmp/cogs-run.err ]; then cat /tmp/cogs-run.err >&2; fi
"#
    );

    let started = Instant::now();
    let output = bash(&script, limits.wall_time + Duration::from_secs(3))?;
    let wall_time = started.elapsed();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let code = parse_tag(&stdout, "COGS_CODE=").unwrap_or_else(|| i64::from(output.status.code().unwrap_or(1)));
    let ns = parse_tag(&stdout, "COGS_NS=").unwrap_or(0);
    let measured = if ns > 0 {
        Duration::from_nanos(u64::try_from(ns).unwrap_or(0))
    } else {
        wall_time
    };
    let timed_out = code == 124 || code == 137 || measured >= limits.wall_time;

    Ok(SandboxStatus {
        exit_code: Some(i32::try_from(code).unwrap_or(1)),
        timed_out,
        memory_exceeded: false,
        peak_memory_bytes: 0,
        wall_time: measured.min(wall_time),
    })
}

pub fn bash(script: &str, timeout: Duration) -> laravel::Result<std::process::Output> {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    let child = Command::new("wsl.exe")
        .args(["-e", "bash", "-lc", script])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| laravel::Error::msg(format!("wsl.exe: {error}")))?;
    let pid = child.id();
    let done = Arc::new(AtomicBool::new(false));
    let flag = done.clone();
    std::thread::spawn(move || {
        let started = Instant::now();
        while started.elapsed() < timeout {
            if flag.load(Ordering::Relaxed) {
                return;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        if !flag.load(Ordering::Relaxed) {
            let _ = Command::new("taskkill")
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    });
    let output = child
        .wait_with_output()
        .map_err(|error| laravel::Error::msg(format!("wsl wait: {error}")))?;
    done.store(true, Ordering::Relaxed);
    Ok(output)
}

fn sh_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

fn parse_tag(text: &str, tag: &str) -> Option<i64> {
    text.lines()
        .find_map(|line| line.trim().strip_prefix(tag))
        .and_then(|value| value.trim().parse().ok())
}

pub fn spawn_worker() -> laravel::Result<u32> {
    let exe = std::env::current_exe().map_err(|error| laravel::Error::msg(format!("current_exe: {error}")))?;
    let cwd = std::env::current_dir().map_err(|error| laravel::Error::msg(format!("cwd: {error}")))?;
    std::fs::create_dir_all("storage/logs").map_err(|error| laravel::Error::msg(format!("logs dir: {error}")))?;
    let log = std::fs::File::create("storage/logs/grader.log")
        .map_err(|error| laravel::Error::msg(format!("grader.log: {error}")))?;
    let err = log
        .try_clone()
        .map_err(|error| laravel::Error::msg(format!("grader.log clone: {error}")))?;

    let mut command = Command::new(exe);
    command
        .arg("cogs:grader")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(err);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0200);
    }

    let child = command
        .spawn()
        .map_err(|error| laravel::Error::msg(format!("spawn grader: {error}")))?;
    Ok(child.id())
}

pub fn kill_pid(pid: u32) {
    let _ = Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
