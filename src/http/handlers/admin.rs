use laravel::auth::Authenticated;
use laravel::http::File;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use tokio::fs;

use crate::models::{Grader, Privilege, Setting, Submission, User};
use crate::support;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let codes = support::privilege_codes(&user).await?;
    if !support::can_manage(user.is_admin, &codes) {
        laravel::abort!(403);
    }
    Ok(inertia::render("admin/Index", props! {}))
}

pub async fn settings(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    deny_unless(&user, support::PRI_SETTINGS).await?;
    let settings = Setting::query().order_by(Setting::name.asc()).get().await?;
    Ok(inertia::render("admin/Settings", props! { settings }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettingValue {
    value: Option<String>,
}

pub async fn update_setting(
    Authenticated(user): Authenticated<User>,
    mut setting: Setting,
    Valid(form): Valid<SettingValue>,
) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_SETTINGS).await?;
    laravel::model::update!(setting {
        value: form.value.as_deref()
    })
    .await?;
    Ok(Redirect::to("/admin/settings"))
}

pub async fn privileges(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    deny_unless(&user, support::PRI_EDIT_PRIVILEGE).await?;
    let privileges = Privilege::query()
        .with(Privilege::user)
        .order_by(Privilege::id.desc())
        .paginate(40)
        .await?;
    let catalog = support::privilege_catalog()
        .into_iter()
        .map(|(id, name)| serde_json::json!({ "id": id, "name": name }))
        .collect::<Vec<_>>();
    Ok(inertia::render("admin/Privileges", props! { privileges, catalog }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewPrivilege {
    #[validate(required)]
    user_id: i64,
    #[validate(required)]
    privilege: i32,
}

pub async fn store_privilege(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewPrivilege>,
) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_EDIT_PRIVILEGE).await?;
    let exists = Privilege::query()
        .filter(Privilege::user_id.eq(form.user_id) & Privilege::privilege.eq(form.privilege))
        .exists()
        .await?;
    if !exists {
        create!(Privilege {
            user_id: Some(form.user_id),
            privilege: form.privilege,
            enabled: true,
        })
        .await?;
    }
    Ok(Redirect::to("/admin/privileges"))
}

pub async fn destroy_privilege(
    Authenticated(user): Authenticated<User>,
    privilege: Privilege,
) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_EDIT_PRIVILEGE).await?;
    privilege.delete().await?;
    Ok(Redirect::to("/admin/privileges"))
}

pub async fn graders(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    deny_unless(&user, support::PRI_MANAGE_GRADER).await?;
    let rows = Grader::query().order_by(Grader::priority.desc()).get().await?;
    let graders = rows
        .iter()
        .map(|grader| {
            serde_json::json!({
                "id": grader.id,
                "address": grader.address,
                "memo": grader.memo,
                "enabled": grader.enabled,
                "priority": grader.priority,
                "pid": grader.pid,
                "last_heartbeat_at": grader.last_heartbeat_at,
                "last_error": grader.last_error,
                "online": grader.online(),
            })
        })
        .collect::<Vec<_>>();
    let toolchain = crate::jobs::wsl::toolchain();
    let backend = if crate::jobs::wsl::enabled() { "wsl" } else { "native" };
    Ok(inertia::render("admin/Graders", props! { graders, toolchain, backend }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewGrader {
    #[validate(required)]
    address: String,
    memo: Option<String>,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    priority: i32,
}

pub async fn store_grader(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewGrader>,
) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_MANAGE_GRADER).await?;
    create!(Grader {
        address: &form.address,
        memo: form.memo.as_deref(),
        enabled: form.enabled,
        priority: form.priority,
    })
    .await?;
    Ok(Redirect::to("/admin/graders"))
}

pub async fn destroy_grader(Authenticated(user): Authenticated<User>, grader: Grader) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_MANAGE_GRADER).await?;
    grader.delete().await?;
    Ok(Redirect::to("/admin/graders"))
}

pub async fn start_grader(Authenticated(user): Authenticated<User>, mut grader: Grader) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_MANAGE_GRADER).await?;
    if grader.online() {
        inertia::flash("toast", "评测机已在运行。")?;
        return Ok(Redirect::to("/admin/graders"));
    }
    if let Some(pid) = grader.pid.filter(|pid| *pid > 0) {
        crate::jobs::wsl::kill_pid(pid as u32);
    }
    let pid = crate::jobs::wsl::spawn_worker()?;
    laravel::model::update!(grader {
        enabled: true,
        pid: pid as i32,
        last_error: None::<String>,
    })
    .await?;
    inertia::flash("toast", format!("已启动评测机 pid={pid}"))?;
    Ok(Redirect::to("/admin/graders"))
}

pub async fn stop_grader(Authenticated(user): Authenticated<User>, mut grader: Grader) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_MANAGE_GRADER).await?;
    laravel::model::update!(grader { enabled: false }).await?;
    if let Some(pid) = grader.pid.filter(|pid| *pid > 0) {
        crate::jobs::wsl::kill_pid(pid as u32);
    }
    laravel::model::update!(grader { pid: None::<i32> }).await?;
    inertia::flash("toast", "评测机已停止。")?;
    Ok(Redirect::to("/admin/graders"))
}

pub async fn clear_form(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    deny_unless(&user, support::PRI_EDIT_USER).await?;
    let count = Submission::query().count().await?;
    let orphans = orphan_sources().await?;
    Ok(inertia::render(
        "admin/ClearRecords",
        props! { count, orphans => orphans.len(), orphanFiles => orphans },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ClearConfirm {
    #[validate(required)]
    confirm: String,
}

pub async fn clear_store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ClearConfirm>,
) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_EDIT_USER).await?;
    if form.confirm != "CLEAR" {
        laravel::validation::invalid!(confirm => "请输入 CLEAR 确认。");
    }
    let orphans = orphan_sources().await?;
    let mut removed = 0;
    for name in &orphans {
        if fs::remove_file(format!("{}/{name}", support::source_dir()))
            .await
            .is_ok()
        {
            removed += 1;
        }
    }
    inertia::flash(
        "toast",
        format!("已清理 {removed} 个没有评测记录的源码文件；提交记录未被删除。"),
    )?;
    Ok(Redirect::to("/admin/clear-records"))
}

/// Source files whose submission row no longer exists. The original site's cleanup page only
/// garbage-collected files on disk; it never deleted submission rows.
async fn orphan_sources() -> laravel::Result<Vec<String>> {
    let dir = support::source_dir();
    if fs::metadata(&dir).await.is_err() {
        return Ok(Vec::new());
    }
    let mut entries = fs::read_dir(dir).await?;
    let mut orphans = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.split('.').next().and_then(|value| value.parse::<i64>().ok()) else {
            continue;
        };
        if !Submission::query().filter(Submission::id.eq(stem)).exists().await? {
            orphans.push(name);
        }
    }
    orphans.sort();
    Ok(orphans)
}

async fn deny_unless(user: &User, need: i32) -> laravel::Result<()> {
    if !support::can(user, need).await? {
        laravel::abort!(403);
    }
    Ok(())
}
pub async fn recalculate_ranks(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    deny_unless(&user, support::PRI_GRADE).await?;
    let users = User::query().get().await?;
    for row in users {
        support::recalculate_user(row.id).await?;
    }
    inertia::flash("toast", "已按原站积分公式重算全部用户等级。")?;
    Ok(Redirect::to("/admin"))
}

pub async fn backup(Authenticated(user): Authenticated<User>) -> laravel::Result<File> {
    deny_unless(&user, support::PRI_SETTINGS).await?;
    Ok(File::download("storage/app/database.sqlite"))
}
