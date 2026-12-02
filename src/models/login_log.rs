use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct LoginLog {
    pub id: i64,
    pub user_id: i64,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    #[default]
    pub logged_at: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
