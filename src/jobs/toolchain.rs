use std::path::PathBuf;

/// Look up an executable on `PATH`, trying the Windows executable extension too.
pub fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exts: &[&str] = if cfg!(windows) { &[".exe", ""] } else { &[""] };
    for dir in std::env::split_paths(&path) {
        for ext in exts {
            let candidate = dir.join(format!("{name}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Resolve a compiler / interpreter name, mirrored from the previous grading code.
pub fn find_binary(name: &str) -> Result<String, String> {
    find_in_path(name)
        .map(|path| path.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{name} not found on PATH"))
}

/// Resolve the Python interpreter used for language 4 and Python checkers.
pub fn find_python() -> Result<String, String> {
    if let Some(launcher) = find_in_path("py") {
        if let Ok(output) = std::process::Command::new(&launcher)
            .args(["-3", "-c", "import sys; print(sys.executable)"])
            .output()
            && output.status.success()
        {
            let resolved = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !resolved.is_empty() && std::path::Path::new(&resolved).is_file() {
                return Ok(resolved);
            }
        }
        return Ok(launcher.to_string_lossy().into_owned());
    }

    for name in ["python3", "python"] {
        if let Some(path) = find_in_path(name) {
            let text = path.to_string_lossy();
            if text.contains("WindowsApps") {
                continue;
            }
            return Ok(path.to_string_lossy().into_owned());
        }
    }

    Err("python interpreter not found on PATH".into())
}
