use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Mail, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let inbox = Mail::query()
        .with(Mail::from)
        .filter(Mail::to_id.eq(user.id))
        .order_by(Mail::id.desc())
        .limit(50)
        .get()
        .await?;
    let sent = Mail::query()
        .with(Mail::to)
        .filter(Mail::from_id.eq(user.id))
        .order_by(Mail::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render("mail/Index", props! { inbox, sent }))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut mail: Mail) -> laravel::Result<Page> {
    if mail.to_id != Some(user.id) && mail.from_id != Some(user.id) {
        laravel::abort!(403);
    }
    if mail.to_id == Some(user.id) && !mail.read {
        update!(mail { read: true }).await?;
    }
    let mail = Mail::query()
        .with(Mail::from)
        .with(Mail::to)
        .find_or_fail(mail.id)
        .await?;

    Ok(inertia::render("mail/Show", props! { mail }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMail {
    #[validate(required)]
    to: String,
    #[validate(required)]
    title: String,
    #[validate(required)]
    body: String,
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<NewMail>) -> laravel::Result<Redirect> {
    let Some(to) = User::query().filter(User::username.eq(&form.to)).first().await? else {
        laravel::validation::invalid!(to => "收件人不存在。");
    };

    create!(Mail {
        from_id: Some(user.id),
        to_id: Some(to.id),
        sent_at: crate::support::unix_now() as i32,
        title: &form.title,
        body: &form.body,
    })
    .await?;

    Ok(Redirect::to("/mail"))
}
