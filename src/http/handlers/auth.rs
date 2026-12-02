use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::home;
use crate::models::{LoginLog, User};
use crate::support;

#[laravel::auth::page(login)]
pub async fn login_form() -> Page {
    inertia::render("auth/Login", props! {})
}

#[laravel::auth::page(home)]
pub async fn home_page() -> Redirect {
    Redirect::to("/")
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required)]
    username: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

pub async fn login(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let Some(mut user) = User::query().filter(User::username.eq(&form.username)).first().await? else {
        invalid!(username => "用户名或密码不正确。");
    };

    let mut ok = auth
        .attempt(&form.username, &form.password)
        .remember(form.remember)
        .await
        .is_ok();

    if !ok {
        let legacy_ok = user
            .legacy_password
            .as_ref()
            .is_some_and(|legacy| md5_hex(form.password.as_str()).eq_ignore_ascii_case(legacy));
        if !legacy_ok {
            invalid!(username => "用户名或密码不正确。");
        }
        update!(user {
            password: form.password.as_str(),
            legacy_password: None::<String>
        })
        .await?;
        auth.login(&user).remember(form.remember).await?;
        ok = true;
    }

    if ok {
        let ip = form.request().ip().to_string();
        let agent = form.request().header("user-agent").map(str::to_string);
        create!(LoginLog {
            user_id: user.id,
            ip: ip.as_str(),
            user_agent: agent.as_deref(),
            logged_at: support::unix_now() as i32,
        })
        .await?;
        if let Some(mut current) = User::find(user.id).await? {
            update!(current { last_ip: ip.as_str() }).await?;
        }
    }

    Ok(Redirect::intended(home::show, ()))
}

#[laravel::query]
pub struct RegisterQuery {
    pub accept: Option<i32>,
}

pub async fn register_form(Query(query): Query<RegisterQuery>, session: Session) -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    if settings
        .get("limit_regallow")
        .is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("false"))
    {
        laravel::abort!(403);
    }
    let eula = settings.get("reg_eula").cloned().unwrap_or_default();
    let (question, answer) = captcha();
    session.put("register_captcha", answer.to_string());
    Ok(inertia::render(
        "auth/Register",
        props! {
            accept => query.accept.unwrap_or(0) == 1,
            eula,
            captcha => question,
            userStyle => settings.get("user_style").cloned().unwrap_or_else(|| "teal".into()),
        },
    ))
}

/// A tiny arithmetic captcha: no image library, no external service, and the answer stays in the
/// session so the form can be checked server-side.
fn captcha() -> (String, i32) {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.subsec_nanos())
        .unwrap_or(0);
    let a = i32::try_from(nanos % 9).unwrap_or(0) + 1;
    let b = i32::try_from((nanos / 7) % 9).unwrap_or(0) + 1;
    let op = if nanos.is_multiple_of(2) { '+' } else { '×' };
    let answer = if op == '+' { a + b } else { a * b };
    (format!("{a} {op} {b} = ?"), answer)
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(
        required,
        min_length(3),
        max_length(24),
        regex(r"\A[a-z0-9][a-z0-9_-]*\z"),
        unique(User::username)
    )]
    username: String,
    #[validate(required, min_length(2), max_length(20))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(max_length(8))]
    real_name: Option<String>,
    #[validate(max_length(200))]
    memo: Option<String>,
    #[validate(max_length(64))]
    password_tip: Option<String>,
    #[validate(max_length(64))]
    password_tip_answer: Option<String>,
    #[validate(required, password, confirmed, min_length(4), max_length(24))]
    password: Password,
    #[validate(required, regex(r"\A1\z"))]
    accept: String,
    #[validate(required)]
    captcha: String,
}

pub async fn register(auth: Auth<User>, session: Session, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let expected = session.pull::<String>("register_captcha");
    if expected.as_deref() != Some(form.captcha.trim()) {
        invalid!(captcha => "验证码不正确，请重新填写。");
    }
    let settings = support::settings_map().await?;
    if settings
        .get("limit_regallow")
        .is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("false"))
    {
        laravel::abort!(403);
    }
    let group = support::setting_int(&settings, "reg_defgroup", 1) as i32;
    let read_force = support::setting_int(&settings, "reg_readforce", 0) as i32;
    let user = create!(User {
        username: &form.username,
        name: &form.name,
        email: &form.email,
        real_name: form.real_name.as_deref(),
        memo: form.memo.as_deref(),
        password_tip: form.password_tip.as_deref(),
        password_tip_answer: form.password_tip_answer.as_deref(),
        password: &form.password,
        group_id: group,
        read_force,
        user_style: settings.get("user_style").cloned(),
        registered_at: Some(support::unix_now() as i32),
    })
    .await?;

    auth.login(&user).await?;
    Ok(Redirect::to("/"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/"))
}

pub async fn forgot_form() -> Page {
    inertia::render("auth/Forgot", props! { step => "ask", username => "", question => "" })
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotLookup {
    #[validate(required)]
    username: String,
}

pub async fn forgot_lookup(Valid(form): Valid<ForgotLookup>) -> laravel::Result<Page> {
    let Some(user) = User::query().filter(User::username.eq(&form.username)).first().await? else {
        invalid!(username => "用户不存在。");
    };
    let question = user
        .password_tip
        .clone()
        .filter(|tip| !tip.is_empty())
        .unwrap_or_else(|| "未设置提示问题，无法在线找回。".into());
    Ok(inertia::render(
        "auth/Forgot",
        props! {
            step => "answer",
            username => user.username,
            question => question,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    username: String,
    #[validate(required)]
    answer: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn reset_password(auth: Auth<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    let Some(mut user) = User::query().filter(User::username.eq(&form.username)).first().await? else {
        invalid!(username => "用户不存在。");
    };
    let stored = user.password_tip_answer.clone().unwrap_or_default();
    if stored.is_empty() || !support::answers_match(&stored, &form.answer) {
        invalid!(answer => "提示问题答案不正确。");
    }
    update!(user {
        password: form.password.as_str()
    })
    .await?;
    auth.login(&user).await?;
    inertia::flash("toast", "密码已重置。")?;
    Ok(Redirect::to("/"))
}

fn md5_hex(input: &str) -> String {
    support::md5_hex(input)
}
