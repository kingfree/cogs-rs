use laravel::auth::{Auth, Authenticated};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use tokio::fs;

use crate::models::{ContestScore, LoginLog, Problem, Submission, User, UserGroup};
use crate::support;

#[laravel::query]
#[derive(serde::Serialize)]
pub struct UserFilters {
    pub gid: Option<i32>,
    pub key: Option<String>,
    pub rank: Option<String>,
    pub order: Option<String>,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    let viewer = auth.user().await?;
    let mut query = User::query();
    if let Some(gid) = filters.gid {
        let ids = support::subgroup_ids(gid).await?;
        query = query.filter(User::group_id.is_in(ids));
    }
    if let Some(key) = filters.key.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        if let Ok(uid) = key.parse::<i64>() {
            query = query.filter(
                User::id.eq(uid)
                    | User::username.contains(key)
                    | User::name.contains(key)
                    | User::real_name.contains(key),
            );
        } else {
            query =
                query.filter(User::username.contains(key) | User::name.contains(key) | User::real_name.contains(key));
        }
    }
    let desc = filters.order.as_deref() == Some("desc");
    query = match filters.rank.as_deref() {
        Some("uid") if desc => query.order_by(User::id.desc()),
        Some("uid") => query.order_by(User::id.asc()),
        Some("nickname") if desc => query.order_by(User::name.desc()),
        Some("nickname") => query.order_by(User::name.asc()),
        Some("accepted") if desc => query.order_by(User::accepted.desc()),
        Some("accepted") => query.order_by(User::accepted.asc()),
        Some("readforce") if desc => query.order_by(User::read_force.desc()),
        Some("readforce") => query.order_by(User::read_force.asc()),
        _ if desc => query.order_by(User::grade.desc()),
        _ => query.order_by(User::grade.asc()),
    };
    let users = query.paginate(support::page_size(&settings)).await?;
    let groups = UserGroup::query().order_by(UserGroup::id.asc()).get().await?;
    let can_view_user = match &viewer {
        Some(user) => support::can(user, support::PRI_VIEW_USER).await?,
        None => false,
    };

    Ok(inertia::render(
        "users/Index",
        props! { users, groups, filters => filters, canViewUser => can_view_user },
    ))
}

pub async fn show(auth: Auth<User>, user: User) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let submissions = Submission::query()
        .with(Submission::problem)
        .filter(Submission::user_id.eq(user.id))
        .order_by(Submission::id.desc())
        .limit(20)
        .get()
        .await?;
    let solved_ids = Submission::query()
        .filter(Submission::user_id.eq(Some(user.id)) & Submission::accepted.eq(1))
        .get()
        .await?
        .into_iter()
        .map(|row| row.problem_id)
        .collect::<Vec<i64>>();
    let solved = if solved_ids.is_empty() {
        Vec::new()
    } else {
        Problem::query()
            .filter(Problem::id.is_in(&solved_ids))
            .order_by(Problem::id.asc())
            .get()
            .await?
    };
    let contest_scores = ContestScore::query()
        .with(ContestScore::round)
        .filter(ContestScore::user_id.eq(Some(user.id)))
        .order_by(ContestScore::submitted_at.desc())
        .limit(20)
        .get()
        .await?;
    let is_self = viewer.as_ref().is_some_and(|current| current.id == user.id);

    let can_edit_user = match &viewer {
        Some(current) => support::can(current, support::PRI_EDIT_USER).await?,
        None => false,
    };
    let can_view_user = match &viewer {
        Some(current) => is_self || support::can(current, support::PRI_VIEW_USER).await?,
        None => false,
    };

    Ok(inertia::render(
        "users/Show",
        props! {
            user,
            submissions,
            solved,
            contestScores => contest_scores,
            isSelf => is_self,
            canEditUser => can_edit_user,
            canViewUser => can_view_user,
        },
    ))
}

pub async fn panel(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render("users/Panel", props! { user }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(16))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = user))]
    email: String,
    real_name: Option<String>,
    memo: Option<String>,
    user_style: Option<String>,
    #[serde(default)]
    navbar_dark: bool,
    wallpaper_file: Option<UploadedFile>,
}

pub async fn update_panel(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ProfileForm>,
) -> laravel::Result<Redirect> {
    let mut wallpaper = user.wallpaper.clone();
    if let Some(file) = form.wallpaper_file {
        let ext = file
            .client_name()
            .rsplit('.')
            .next()
            .unwrap_or("png")
            .to_ascii_lowercase();
        let allowed = ["png", "jpg", "jpeg", "gif", "webp"];
        if !allowed.contains(&ext.as_str()) {
            laravel::validation::invalid!(wallpaper_file => "只允许图片文件。");
        }
        fs::create_dir_all("public/wallpapers").await?;
        let path = format!("wallpapers/{}.{}", user.id, ext);
        fs::write(format!("public/{path}"), file.bytes().await?).await?;
        wallpaper = Some(format!("/{path}"));
    }
    laravel::model::update!(user {
        name: &form.name,
        email: &form.email,
        real_name: form.real_name.as_deref(),
        memo: form.memo.as_deref(),
        user_style: form.user_style.as_deref(),
        navbar_dark: form.navbar_dark,
        wallpaper: wallpaper.as_deref(),
    })
    .await?;
    inertia::flash("toast", "设置已保存。")?;
    Ok(Redirect::to("/settings"))
}

#[laravel::query]
pub struct LoginLogFilters {
    pub uid: Option<i64>,
}

pub async fn login_logs(auth: Auth<User>, Query(filters): Query<LoginLogFilters>) -> laravel::Result<Page> {
    let Some(viewer) = auth.user().await? else {
        laravel::abort!(403);
    };
    let uid = filters.uid.unwrap_or(viewer.id);
    if uid != viewer.id && !support::can(&viewer, support::PRI_VIEW_USER).await? {
        laravel::abort!(403);
    }
    let logs = LoginLog::query()
        .with(LoginLog::user)
        .filter(LoginLog::user_id.eq(uid))
        .order_by(LoginLog::id.desc())
        .paginate(50)
        .await?;
    Ok(inertia::render(
        "admin/LoginLogs",
        props! { logs, uid, canViewAll => viewer.is_admin || support::can(&viewer, support::PRI_VIEW_USER).await?, },
    ))
}
pub async fn admin_edit(Authenticated(viewer): Authenticated<User>, user: User) -> laravel::Result<Page> {
    if !support::can(&viewer, support::PRI_EDIT_USER).await? {
        laravel::abort!(403);
    }
    let groups = UserGroup::query().order_by(UserGroup::id.asc()).get().await?;
    Ok(inertia::render("admin/UserEdit", props! { user, groups }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct AdminUserForm {
    #[validate(required, max_length(16))]
    name: String,
    #[validate(required, email)]
    email: String,
    #[validate(max_length(8))]
    real_name: Option<String>,
    #[validate(max_length(200))]
    memo: Option<String>,
    #[serde(default)]
    read_force: i32,
    #[serde(default)]
    group_id: i32,
    #[serde(default)]
    reset_password: bool,
}

pub async fn admin_update(
    Authenticated(viewer): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<AdminUserForm>,
) -> laravel::Result<Redirect> {
    if !support::can(&viewer, support::PRI_EDIT_USER).await? {
        laravel::abort!(403);
    }
    if form.email.to_lowercase() != user.email.to_lowercase()
        && User::query()
            .filter(User::email.eq(&form.email) & User::id.ne(user.id))
            .exists()
            .await?
    {
        laravel::validation::invalid!(email => "该邮箱已被其他用户使用。");
    }
    laravel::model::update!(user {
        name: &form.name,
        email: &form.email,
        real_name: form.real_name.as_deref(),
        memo: form.memo.as_deref(),
        read_force: form.read_force,
        group_id: form.group_id,
    })
    .await?;
    if form.reset_password {
        let password = laravel::hash::make("cogs").await?;
        laravel::model::update!(user {
            password: password.as_str(),
        })
        .await?;
    }
    inertia::flash("toast", "用户资料已更新。")?;
    Ok(Redirect::to(format!("/users/{}", user.id)))
}

pub async fn admin_destroy(Authenticated(viewer): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    if !support::can(&viewer, support::PRI_EDIT_USER).await? {
        laravel::abort!(403);
    }
    if user.id == viewer.id {
        laravel::validation::invalid!(user => "不能删除当前登录账号。");
    }
    user.delete().await?;
    inertia::flash("toast", "用户已删除；其提交与评论保留为历史记录。")?;
    Ok(Redirect::to("/users"))
}
