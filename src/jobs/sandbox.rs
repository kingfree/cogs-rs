use std::path::Path;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct SandboxLimits {
    pub wall_time: Duration,
    pub memory_bytes: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct SandboxStatus {
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub memory_exceeded: bool,
    pub peak_memory_bytes: u64,
    pub wall_time: Duration,
}

pub async fn run(argv: &[String], workdir: &Path, limits: &SandboxLimits) -> laravel::Result<SandboxStatus> {
    let argv = argv.to_vec();
    let workdir = workdir.to_path_buf();
    let limits = limits.clone();

    tokio::task::spawn_blocking(move || run_blocking(&argv, &workdir, &limits))
        .await
        .map_err(|error| laravel::Error::msg(format!("sandbox join: {error}")))?
}

fn run_blocking(argv: &[String], workdir: &Path, limits: &SandboxLimits) -> laravel::Result<SandboxStatus> {
    if argv.is_empty() {
        return Err(laravel::Error::msg("sandbox: empty command"));
    }

    #[cfg(windows)]
    {
        windows::run_job_object(argv, workdir, limits)
    }

    #[cfg(not(windows))]
    {
        unix::run_process(argv, workdir, limits)
    }
}

pub fn minimal_env(workdir: &Path, exe: &Path) -> Vec<(String, String)> {
    let tmp = workdir.join("tmp");
    let tmp_s = tmp.to_string_lossy().into_owned();
    let mut env = vec![
        ("TEMP".into(), tmp_s.clone()),
        ("TMP".into(), tmp_s.clone()),
        ("TMPDIR".into(), tmp_s),
    ];

    for key in [
        "SYSTEMROOT",
        "SYSTEMDRIVE",
        "WINDIR",
        "NUMBER_OF_PROCESSORS",
        "PROCESSOR_ARCHITECTURE",
    ] {
        if let Ok(value) = std::env::var(key) {
            env.push((key.into(), value));
        }
    }

    if let Some(dir) = exe.parent() {
        let dir_s = dir.to_string_lossy().into_owned();
        env.push(("PATH".into(), dir_s.clone()));
        let is_python = exe
            .file_stem()
            .and_then(|name| name.to_str())
            .is_some_and(|stem| stem.to_ascii_lowercase().contains("python"));
        if is_python {
            env.push(("PYTHONUTF8".into(), "1".into()));
            env.push(("PYTHONDONTWRITEBYTECODE".into(), "1".into()));
            // A POSIX interpreter locates its stdlib on its own; PYTHONHOME=/usr/bin makes it abort.
            if cfg!(windows) {
                env.push(("PYTHONHOME".into(), dir_s));
            }
        }
    }

    env
}

#[cfg(windows)]
mod windows {
    use super::{SandboxLimits, SandboxStatus, minimal_env};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::time::Instant;

    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows::Win32::Security::SECURITY_ATTRIBUTES;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
    };
    use windows::Win32::System::Threading::{
        CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, CREATE_SUSPENDED,
        CREATE_UNICODE_ENVIRONMENT, CreateProcessW, GetExitCodeProcess, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION,
        ResumeThread, STARTF_USESHOWWINDOW, STARTF_USESTDHANDLES, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
    };
    use windows::core::{BOOL, PCWSTR, PWSTR};

    struct OwnedHandle(HANDLE);

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }
    }

    pub fn run_job_object(argv: &[String], workdir: &Path, limits: &SandboxLimits) -> laravel::Result<SandboxStatus> {
        std::fs::create_dir_all(workdir.join("tmp"))
            .map_err(|error| laravel::Error::msg(format!("sandbox tmp: {error}")))?;

        let exe = Path::new(&argv[0]);
        let command_line = build_command_line(argv);
        let env = build_env_block(&minimal_env(workdir, exe));
        let mut cmd_wide = wide(&command_line);
        let app_wide = wide_path(exe);
        let cwd_wide = wide_path(workdir);
        let flags = CREATE_SUSPENDED
            | CREATE_UNICODE_ENVIRONMENT
            | CREATE_NEW_PROCESS_GROUP
            | CREATE_NO_WINDOW
            | CREATE_BREAKAWAY_FROM_JOB;
        let pi = create_suspended(&app_wide, &mut cmd_wide, &env, &cwd_wide, flags)?;
        finish_job(pi, limits)
    }

    fn create_suspended(
        app: &[u16],
        cmd: &mut [u16],
        env: &[u16],
        cwd: &[u16],
        flags: PROCESS_CREATION_FLAGS,
    ) -> laravel::Result<PROCESS_INFORMATION> {
        unsafe {
            let sa = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: std::ptr::null_mut(),
                bInheritHandle: BOOL(1),
            };
            let nul = CreateFileW(
                windows::core::w!("NUL"),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                Some(&sa),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
            .map_err(|error| laravel::Error::msg(format!("sandbox NUL: {error}")))?;
            let _nul = OwnedHandle(nul);

            let si = STARTUPINFOW {
                cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                dwFlags: STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW,
                wShowWindow: 0,
                hStdInput: nul,
                hStdOutput: nul,
                hStdError: nul,
                ..Default::default()
            };

            let mut pi = PROCESS_INFORMATION::default();
            let env_ptr = env.as_ptr() as *const std::ffi::c_void;
            let created = CreateProcessW(
                PCWSTR(app.as_ptr()),
                Some(PWSTR(cmd.as_mut_ptr())),
                None,
                None,
                true,
                flags,
                Some(env_ptr),
                PCWSTR(cwd.as_ptr()),
                &si,
                &mut pi,
            );

            match created {
                Ok(()) => Ok(pi),
                Err(error) => {
                    let flags = PROCESS_CREATION_FLAGS(flags.0 & !CREATE_BREAKAWAY_FROM_JOB.0);
                    CreateProcessW(
                        PCWSTR(app.as_ptr()),
                        Some(PWSTR(cmd.as_mut_ptr())),
                        None,
                        None,
                        true,
                        flags,
                        Some(env_ptr),
                        PCWSTR(cwd.as_ptr()),
                        &si,
                        &mut pi,
                    )
                    .map_err(|inner| laravel::Error::msg(format!("CreateProcessW: {error} / {inner}")))?;
                    Ok(pi)
                }
            }
        }
    }

    fn finish_job(pi: PROCESS_INFORMATION, limits: &SandboxLimits) -> laravel::Result<SandboxStatus> {
        unsafe {
            let process = OwnedHandle(pi.hProcess);
            let thread = OwnedHandle(pi.hThread);
            let job = CreateJobObjectW(None, PCWSTR::null())
                .map_err(|error| laravel::Error::msg(format!("CreateJobObjectW: {error}")))?;
            let job = OwnedHandle(job);

            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags =
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
            info.BasicLimitInformation.ActiveProcessLimit = 16;

            if let Some(bytes) = limits.memory_bytes.filter(|value| *value > 0) {
                info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                info.ProcessMemoryLimit = usize::try_from(bytes).unwrap_or(usize::MAX);
            }

            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const std::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .map_err(|error| laravel::Error::msg(format!("SetInformationJobObject: {error}")))?;

            if AssignProcessToJobObject(job.0, process.0).is_err() {
                let _ = TerminateProcess(process.0, 1);
                return Err(laravel::Error::msg("AssignProcessToJobObject failed; process killed"));
            }

            ResumeThread(thread.0);

            let timeout_ms = u32::try_from(limits.wall_time.as_millis()).unwrap_or(u32::MAX);
            let started = Instant::now();
            let wait = WaitForSingleObject(process.0, timeout_ms);
            let mut timed_out = wait == WAIT_TIMEOUT;

            if timed_out {
                let _ = TerminateJobObject(job.0, 1);
                if WaitForSingleObject(process.0, 2_000) != WAIT_OBJECT_0 {
                    let _ = TerminateProcess(process.0, 1);
                    taskkill(pi.dwProcessId);
                    let _ = WaitForSingleObject(process.0, 2_000);
                }
            }

            let wall_time = started.elapsed();
            if wall_time >= limits.wall_time {
                timed_out = true;
            }

            let mut exit: u32 = 1;
            let _ = GetExitCodeProcess(process.0, &mut exit);

            let mut query = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            let mut peak_memory_bytes = 0u64;
            if QueryInformationJobObject(
                Some(job.0),
                JobObjectExtendedLimitInformation,
                &mut query as *mut _ as *mut std::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                None,
            )
            .is_ok()
            {
                peak_memory_bytes = query.PeakProcessMemoryUsed as u64;
            }

            let memory_exceeded = limits.memory_bytes.is_some_and(|limit| peak_memory_bytes >= limit);

            Ok(SandboxStatus {
                exit_code: Some(exit as i32),
                timed_out,
                memory_exceeded,
                peak_memory_bytes,
                wall_time,
            })
        }
    }

    fn taskkill(pid: u32) {
        let _ = std::process::Command::new("taskkill")
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn wide_path(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
    }

    fn build_command_line(argv: &[String]) -> String {
        argv.iter().map(|arg| quote(arg)).collect::<Vec<_>>().join(" ")
    }

    fn quote(arg: &str) -> String {
        if arg.is_empty() {
            return "\"\"".into();
        }
        let needs = arg
            .bytes()
            .any(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'"'));
        if !needs {
            return arg.to_string();
        }

        let mut out = String::from("\"");
        let mut slashes = 0usize;
        for ch in arg.chars() {
            match ch {
                '\\' => slashes += 1,
                '"' => {
                    out.extend(std::iter::repeat_n('\\', slashes * 2 + 1));
                    out.push('"');
                    slashes = 0;
                }
                _ => {
                    out.extend(std::iter::repeat_n('\\', slashes));
                    slashes = 0;
                    out.push(ch);
                }
            }
        }
        out.extend(std::iter::repeat_n('\\', slashes * 2));
        out.push('"');
        out
    }

    fn build_env_block(pairs: &[(String, String)]) -> Vec<u16> {
        let mut block = Vec::new();
        for (key, value) in pairs {
            block.extend(format!("{key}={value}").encode_utf16());
            block.push(0);
        }
        block.push(0);
        if block.len() == 1 {
            block.push(0);
        }
        block
    }
}

#[cfg(not(windows))]
mod unix {
    use super::{SandboxLimits, SandboxStatus, minimal_env};
    use std::path::Path;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    pub fn run_process(argv: &[String], workdir: &Path, limits: &SandboxLimits) -> laravel::Result<SandboxStatus> {
        let _ = std::fs::create_dir_all(workdir.join("tmp"));
        let mut command = Command::new(&argv[0]);
        command
            .args(&argv[1..])
            .current_dir(workdir)
            .env_clear()
            .envs(minimal_env(workdir, Path::new(&argv[0])))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let started = Instant::now();
        let mut child = command
            .spawn()
            .map_err(|error| laravel::Error::msg(format!("spawn: {error}")))?;

        let timed_out = wait_with_timeout(&mut child, limits.wall_time)?;
        if timed_out {
            let _ = child.kill();
            let _ = child.wait();
        }

        let status = if timed_out { None } else { child.wait().ok() };

        Ok(SandboxStatus {
            exit_code: status.and_then(|code| code.code()),
            timed_out,
            memory_exceeded: false,
            peak_memory_bytes: 0,
            wall_time: started.elapsed(),
        })
    }

    fn wait_with_timeout(child: &mut std::process::Child, limit: Duration) -> laravel::Result<bool> {
        let deadline = Instant::now() + limit;
        loop {
            match child.try_wait() {
                Ok(Some(_)) => return Ok(false),
                Ok(None) if Instant::now() >= deadline => return Ok(true),
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(error) => return Err(laravel::Error::msg(format!("wait: {error}"))),
            }
        }
    }
}
