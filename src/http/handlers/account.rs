use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePassword {
    #[validate(required)]
    current_password: Password,
    #[validate(required, password, confirmed, min_length(4), max_length(24))]
    password: Password,
}

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ChangePassword>,
) -> laravel::Result<Redirect> {
    if !laravel::hash::check(form.current_password.as_str(), &user.password).await {
        laravel::validation::invalid!(current_password => "当前密码不正确。");
    }
    laravel::model::update!(user {
        password: form.password.as_str(),
    })
    .await?;
    inertia::flash("toast", "密码已更新。")?;
    Ok(Redirect::to("/settings"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SecurityQuestion {
    #[validate(required)]
    current_password: Password,
    #[validate(max_length(64))]
    password_tip: Option<String>,
    #[validate(max_length(64))]
    password_tip_answer: Option<String>,
}

pub async fn update_security(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<SecurityQuestion>,
) -> laravel::Result<Redirect> {
    if !laravel::hash::check(form.current_password.as_str(), &user.password).await {
        laravel::validation::invalid!(current_password => "当前密码不正确。");
    }
    laravel::model::update!(user {
        password_tip: form.password_tip.as_deref(),
        password_tip_answer: form.password_tip_answer.as_deref(),
    })
    .await?;
    inertia::flash("toast", "找回密码提示已更新。")?;
    Ok(Redirect::to("/settings"))
}
