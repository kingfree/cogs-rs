use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Problem, User};

#[model]
pub struct Comment {
    pub id: i64,
    pub problem_id: Option<i64>,
    pub user_id: Option<i64>,
    pub detail: Option<String>,
    #[default]
    pub posted_at: i32,
    #[default]
    pub show_code: bool,
    #[default]
    pub parent_id: i32,
    #[default]
    pub page_id: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub problem: BelongsTo<Option<Problem>>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
