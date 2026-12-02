use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model(table = "mails")]
pub struct Mail {
    pub id: i64,
    pub from_id: Option<i64>,
    pub to_id: Option<i64>,
    #[default]
    pub sent_at: i32,
    #[default]
    pub read: bool,
    pub title: String,
    pub body: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "from_id")]
    pub from: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "to_id")]
    pub to: BelongsTo<Option<User>>,
}
