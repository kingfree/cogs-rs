use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{User, UserGroup};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    deny(&user, crate::support::PRI_GROUP).await?;
    let groups = UserGroup::query().order_by(UserGroup::id.asc()).get().await?;
    Ok(inertia::render("admin/Groups", props! { groups }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct GroupForm {
    #[validate(required, max_length(64))]
    name: String,
    memo: Option<String>,
    #[serde(default)]
    parent_id: i32,
    #[serde(default)]
    admin_user_id: i32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<GroupForm>,
) -> laravel::Result<Redirect> {
    deny(&user, crate::support::PRI_GROUP).await?;
    create!(UserGroup {
        name: &form.name,
        memo: form.memo.as_deref(),
        parent_id: form.parent_id,
        admin_user_id: form.admin_user_id,
    })
    .await?;
    Ok(Redirect::to("/admin/groups"))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut group: UserGroup,
    Valid(form): Valid<GroupForm>,
) -> laravel::Result<Redirect> {
    deny(&user, crate::support::PRI_GROUP).await?;
    laravel::model::update!(group {
        name: &form.name,
        memo: form.memo.as_deref(),
        parent_id: form.parent_id,
        admin_user_id: form.admin_user_id,
    })
    .await?;
    Ok(Redirect::to("/admin/groups"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct AssignGroup {
    #[validate(required)]
    user_id: i64,
    #[validate(required)]
    group_id: i32,
}

pub async fn assign(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<AssignGroup>,
) -> laravel::Result<Redirect> {
    deny(&user, crate::support::PRI_GROUP).await?;
    let Some(mut target) = User::find(form.user_id).await? else {
        laravel::validation::invalid!(user_id => "用户不存在。");
    };
    laravel::model::update!(target {
        group_id: form.group_id
    })
    .await?;
    inertia::flash("toast", "已调整用户分组。")?;
    Ok(Redirect::to("/admin/groups"))
}

async fn deny(user: &User, need: i32) -> laravel::Result<()> {
    if !crate::support::can(user, need).await? {
        laravel::abort!(403);
    }
    Ok(())
}
