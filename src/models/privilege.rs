use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Privilege {
    pub id: i64,
    pub user_id: Option<i64>,
    #[default]
    pub privilege: i32,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
