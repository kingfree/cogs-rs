use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct UserGroup {
    pub id: i64,
    pub name: String,
    pub memo: Option<String>,
    #[default]
    pub admin_user_id: i32,
    #[default]
    pub parent_id: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
