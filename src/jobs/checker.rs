use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use super::toolchain;

/// The checker flavours the original site accepted for plugin 0 / 3, in lookup order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckerKind {
    Exe,
    Python,
    Cmd,
    Shell,
}

#[derive(Clone, Debug)]
pub struct Checker {
    pub path: PathBuf,
    pub kind: CheckerKind,
}

impl Checker {
    pub fn label(&self) -> &'static str {
        match self.kind {
            CheckerKind::Exe => "checker.exe",
            CheckerKind::Python => "checker.py",
            CheckerKind::Cmd => "checker.cmd",
            CheckerKind::Shell => "checker.sh",
        }
    }
}

/// Find a checker in a problem data directory.
///
/// Priority matches the task contract: checker.exe, checker.py, checker.cmd, checker.sh.
pub fn find(data_dir: &Path) -> Option<Checker> {
    const CANDIDATES: [(&str, CheckerKind); 4] = [
        ("checker.exe", CheckerKind::Exe),
        ("checker.py", CheckerKind::Python),
        ("checker.cmd", CheckerKind::Cmd),
        ("checker.sh", CheckerKind::Shell),
    ];
    for (name, kind) in CANDIDATES {
        let path = data_dir.join(name);
        if path.is_file() {
            return Some(Checker { path, kind });
        }
    }
    None
}

/// Run a checker with `{input} {output} {answer}`.
///
/// Exit code 0 means accepted, any non-zero exit code means wrong answer.
/// A spawn failure or a timeout is returned as `Err` so the caller can fall back
/// to the simple comparison and annotate the result.
pub async fn run(
    checker: &Checker,
    workdir: &Path,
    input: &Path,
    output: &Path,
    answer: &Path,
) -> Result<bool, String> {
    let checker_path = command_path(&checker.path);
    let mut command = match checker.kind {
        CheckerKind::Exe => Command::new(&checker_path),
        CheckerKind::Python => {
            let python = toolchain::find_python()?;
            let mut command = Command::new(python);
            command.arg(&checker_path);
            command
        }
        CheckerKind::Cmd => {
            let mut command = Command::new("cmd");
            command.args(["/C"]).arg(&checker_path);
            command
        }
        CheckerKind::Shell => {
            let mut command = Command::new("sh");
            command.arg(&checker_path);
            command
        }
    };

    command
        .arg(command_path(input))
        .arg(command_path(output))
        .arg(command_path(answer))
        .current_dir(workdir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);

    let mut child = command.spawn().map_err(|error| format!("checker 启动失败: {error}"))?;

    match tokio::time::timeout(Duration::from_secs(10), child.wait()).await {
        Ok(Ok(status)) => Ok(status.success()),
        Ok(Err(error)) => Err(format!("checker 等待失败: {error}")),
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err("checker 超时".into())
        }
    }
}

/// Convert a canonicalized Windows path into the form ordinary tools accept.
///
/// `std::fs::canonicalize` returns extended-length paths (`\\?\C:\...`) on Windows;
/// `cmd`, `fc` and Python checkers do not reliably accept that prefix.
fn command_path(path: &Path) -> String {
    let text = path.to_string_lossy().into_owned();
    #[cfg(windows)]
    {
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return rest.to_string();
        }
    }
    text
}
