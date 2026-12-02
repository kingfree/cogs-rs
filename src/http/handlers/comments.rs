use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::Comment;
use crate::support;

#[laravel::query]
#[derive(serde::Serialize)]
pub struct CommentFilters {
    pub pid: Option<i64>,
    pub uid: Option<i64>,
    pub key: Option<String>,
}

pub async fn index(Query(filters): Query<CommentFilters>) -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    let mut query = Comment::query().with(Comment::user).with(Comment::problem);
    if let Some(pid) = filters.pid {
        query = query.filter(Comment::problem_id.eq(Some(pid)));
    }
    if let Some(uid) = filters.uid {
        query = query.filter(Comment::user_id.eq(Some(uid)));
    }
    if let Some(key) = filters.key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(Comment::detail.contains(key));
    }
    let comments = query
        .order_by(Comment::id.desc())
        .paginate(support::page_size(&settings))
        .await?;

    Ok(inertia::render(
        "problems/Comments",
        props! { comments, filters => filters },
    ))
}
