use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Setting {
    pub id: i64,
    pub name: String,
    pub value: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
