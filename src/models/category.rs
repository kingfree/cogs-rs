use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub memo: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
