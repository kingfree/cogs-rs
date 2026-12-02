use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::jobs::{GradeSubmission, wsl};
use crate::models::{Grader, Submission};
use crate::support;

const ADDRESS: &str = "wsl";

/// Run the WSL grader worker (heartbeat + pending submissions), or manage it.
#[command("cogs:grader")]
pub async fn grader(
    /// Install gcc/g++/python3/fpc inside WSL.
    #[arg(long)]
    install: bool,
    /// Print WSL compiler status and exit.
    #[arg(long)]
    status: bool,
    /// Stop a running grader worker.
    #[arg(long)]
    stop: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    if status {
        console.line(format!("wsl available: {}", wsl::available()));
        console.line(format!("backend enabled: {}", wsl::enabled()));
        console.line(wsl::toolchain());
        if let Some(grader) = find_wsl_grader().await? {
            console.line(format!(
                "grader id={} enabled={} pid={:?} heartbeat={:?} online={}",
                grader.id,
                grader.enabled,
                grader.pid,
                grader.last_heartbeat_at,
                grader.online()
            ));
        }
        return Ok(());
    }

    if install {
        console.info("正在 WSL 中安装编译器…");
        let text = wsl::install_compilers()?;
        console.line(text);
        return Ok(());
    }

    if stop {
        stop_worker(console).await?;
        return Ok(());
    }

    run_worker(console).await
}

pub async fn stop_worker(console: &mut Console) -> laravel::Result<()> {
    let Some(mut grader) = find_wsl_grader().await? else {
        console.warn("没有 WSL 评测机记录。");
        return Ok(());
    };
    if let Some(pid) = grader.pid.filter(|pid| *pid > 0) {
        wsl::kill_pid(pid as u32);
        console.info(format!("已停止进程 {pid}"));
    }
    update!(grader {
        enabled: false,
        pid: None::<i32>,
        last_error: None::<String>,
    })
    .await?;
    Ok(())
}

async fn run_worker(console: &mut Console) -> laravel::Result<()> {
    if !wsl::available() {
        return Err(laravel::Error::msg("未检测到 WSL，无法启动评测机。"));
    }

    let pid = std::process::id() as i32;
    let mut grader = ensure_wsl_grader().await?;
    update!(grader {
        enabled: true,
        pid,
        last_heartbeat_at: support::unix_now() as i32,
        last_error: None::<String>,
        memo: "WSL local grader",
    })
    .await?;
    console.info(format!("评测机已启动 pid={pid} backend=wsl"));

    loop {
        if let Err(error) = heartbeat(pid).await {
            tracing::error!("grader heartbeat: {error}");
        }

        match next_pending().await {
            Ok(Some(submission_id)) => {
                console.line(format!("judging submission {submission_id}"));
                if let Err(error) = (GradeSubmission { submission_id }).dispatch_sync().await {
                    let _ = record_error(&error.to_string()).await;
                    console.error(format!("grade failed: {error}"));
                }
            }
            Ok(None) => tokio::time::sleep(std::time::Duration::from_millis(400)).await,
            Err(error) => {
                let _ = record_error(&error.to_string()).await;
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }
        }

        if should_stop().await {
            console.info("评测机收到停止信号。");
            break;
        }
    }

    if let Some(mut grader) = find_wsl_grader().await? {
        update!(grader {
            enabled: false,
            pid: None::<i32>,
        })
        .await?;
    }

    Ok(())
}

async fn heartbeat(pid: i32) -> laravel::Result<()> {
    if let Some(mut grader) = find_wsl_grader().await? {
        update!(grader {
            enabled: true,
            pid,
            last_heartbeat_at: support::unix_now() as i32,
        })
        .await?;
    }
    Ok(())
}

async fn should_stop() -> bool {
    match find_wsl_grader().await {
        Ok(Some(grader)) => !grader.enabled,
        _ => false,
    }
}

async fn next_pending() -> laravel::Result<Option<i64>> {
    let row = Submission::query()
        .filter(Submission::result.eq("Pending"))
        .order_by(Submission::id.asc())
        .first()
        .await?;
    Ok(row.map(|submission| submission.id))
}

async fn ensure_wsl_grader() -> laravel::Result<Grader> {
    if let Some(grader) = find_wsl_grader().await? {
        return Ok(grader);
    }
    create!(Grader {
        address: ADDRESS,
        memo: "WSL local grader",
        enabled: true,
        priority: 100,
    })
    .await
}

async fn find_wsl_grader() -> laravel::Result<Option<Grader>> {
    Grader::query().filter(Grader::address.eq(ADDRESS)).first().await
}

async fn record_error(message: &str) -> laravel::Result<()> {
    if let Some(mut grader) = find_wsl_grader().await? {
        update!(grader {
            last_error: message.chars().take(500).collect::<String>(),
        })
        .await?;
    }
    Ok(())
}
