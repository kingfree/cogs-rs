use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Comment, Page as CmsPage, User};
use crate::support;

#[laravel::query]
#[derive(serde::Serialize)]
pub struct PageFilters {
    pub key: Option<String>,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<PageFilters>) -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    let user = auth.user().await?;
    let force = user.as_ref().map(|u| u.read_force).unwrap_or(0);
    let mut query = CmsPage::query().filter(CmsPage::read_force.le(force));
    if let Some(key) = filters.key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(CmsPage::title.contains(key) | CmsPage::body.contains(key));
    }
    let pages = query
        .order_by(CmsPage::id.desc())
        .paginate(support::page_size(&settings))
        .await?;
    let can_edit = match &user {
        Some(current) => support::can(current, support::PRI_EDIT_PAGE).await?,
        None => false,
    };

    Ok(inertia::render(
        "pages/Index",
        props! { pages, filters => filters, canEdit => can_edit },
    ))
}

pub async fn show(auth: Auth<User>, page: CmsPage) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let force = user.as_ref().map(|u| u.read_force).unwrap_or(0);
    if page.read_force > force && !user.as_ref().is_some_and(|u| u.is_admin) {
        laravel::abort!(403);
    }
    if page.group_id > 0
        && let Some(current) = &user
        && !support::can(current, support::PRI_VIEW_PAGE).await?
        && !support::group_allows(current, page.group_id).await?
    {
        laravel::abort!(403);
    }
    let comments = Comment::query()
        .with(Comment::user)
        .filter(Comment::page_id.eq(page.id as i32))
        .order_by(Comment::id.asc())
        .get()
        .await?;
    let can_edit = match &user {
        Some(current) => support::can(current, support::PRI_EDIT_PAGE).await?,
        None => false,
    };
    Ok(inertia::render(
        "pages/Show",
        props! { page, comments, canComment => user.is_some(), canEdit => can_edit },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !support::can(&user, support::PRI_EDIT_PAGE).await? {
        laravel::abort!(403);
    }
    Ok(inertia::render("pages/Edit", props! { page => None::<CmsPage> }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, page: CmsPage) -> laravel::Result<Page> {
    if !support::can(&user, support::PRI_EDIT_PAGE).await? {
        laravel::abort!(403);
    }
    Ok(inertia::render("pages/Edit", props! { page => Some(page) }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PageForm {
    #[validate(required)]
    title: String,
    #[validate(required)]
    body: String,
    #[serde(default)]
    read_force: i32,
    #[serde(default)]
    group_id: i32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PageForm>,
) -> laravel::Result<Redirect> {
    if !support::can(&user, support::PRI_EDIT_PAGE).await? {
        laravel::abort!(403);
    }
    let now = support::unix_now() as i32;
    let page = laravel::model::create!(CmsPage {
        user_id: user.id,
        title: &form.title,
        body: &form.body,
        read_force: form.read_force,
        group_id: form.group_id,
        posted_at: now,
        edited_at: now,
    })
    .await?;
    Ok(Redirect::to(format!("/pages/{}", page.id)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut page: CmsPage,
    Valid(form): Valid<PageForm>,
) -> laravel::Result<Redirect> {
    if !support::can(&user, support::PRI_EDIT_PAGE).await? {
        laravel::abort!(403);
    }
    laravel::model::update!(page {
        title: &form.title,
        body: &form.body,
        read_force: form.read_force,
        group_id: form.group_id,
        edited_at: support::unix_now() as i32,
    })
    .await?;
    Ok(Redirect::to(format!("/pages/{}", page.id)))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PageComment {
    #[validate(required)]
    detail: String,
    #[serde(default)]
    parent_id: i32,
}

pub async fn comment(
    Authenticated(user): Authenticated<User>,
    page: CmsPage,
    Valid(form): Valid<PageComment>,
) -> laravel::Result<Redirect> {
    laravel::model::create!(Comment {
        problem_id: Some(0),
        page_id: page.id as i32,
        user_id: Some(user.id),
        detail: &form.detail,
        posted_at: support::unix_now() as i32,
        parent_id: form.parent_id,
    })
    .await?;
    Ok(Redirect::to(format!("/pages/{}", page.id)))
}
