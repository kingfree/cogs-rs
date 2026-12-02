use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Comment, Submission, User};

#[model]
pub struct Problem {
    pub id: i64,
    pub name: String,
    pub filename: String,
    pub detail: Option<String>,
    #[default]
    pub read_force: i32,
    #[default]
    pub submittable: bool,
    #[default]
    pub last_ac_user_id: i32,
    #[default]
    pub added_at: i32,
    #[default]
    pub author_id: i64,
    #[default]
    pub data_count: i32,
    #[default]
    pub submit_count: i32,
    #[default]
    pub accept_count: i32,
    #[default]
    pub time_limit: i32,
    #[default]
    pub difficulty: i32,
    pub memory_limit: Option<i32>,
    #[default]
    pub plugin: i32,
    #[default]
    pub group_id: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "author_id")]
    pub author: BelongsTo<User>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[has_many]
    pub submissions: HasMany<Submission>,
}
