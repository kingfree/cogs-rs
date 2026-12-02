use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Page {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub posted_at: i32,
    #[default]
    pub edited_at: i32,
    pub title: String,
    #[default]
    pub read_force: i32,
    #[default]
    pub group_id: i32,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
