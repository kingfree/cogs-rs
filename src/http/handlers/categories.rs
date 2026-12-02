use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Category, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !crate::support::can(&user, crate::support::PRI_CATEGORY).await? {
        laravel::abort!(403);
    }
    let categories = Category::query().order_by(Category::id.asc()).get().await?;
    Ok(inertia::render("admin/Categories", props! { categories }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryForm {
    #[validate(required, max_length(64))]
    name: String,
    memo: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CategoryForm>,
) -> laravel::Result<Redirect> {
    if !crate::support::can(&user, crate::support::PRI_CATEGORY).await? {
        laravel::abort!(403);
    }
    create!(Category {
        name: &form.name,
        memo: form.memo.as_deref(),
    })
    .await?;
    Ok(Redirect::to("/admin/categories"))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut category: Category,
    Valid(form): Valid<CategoryForm>,
) -> laravel::Result<Redirect> {
    if !crate::support::can(&user, crate::support::PRI_CATEGORY).await? {
        laravel::abort!(403);
    }
    laravel::model::update!(category {
        name: &form.name,
        memo: form.memo.as_deref(),
    })
    .await?;
    Ok(Redirect::to("/admin/categories"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    if !crate::support::can(&user, crate::support::PRI_CATEGORY).await? {
        laravel::abort!(403);
    }
    category.delete().await?;
    Ok(Redirect::to("/admin/categories"))
}
