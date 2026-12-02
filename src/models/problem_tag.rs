use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Category, Problem};

#[model]
pub struct ProblemTag {
    pub id: i64,
    pub problem_id: i64,
    pub category_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub problem: BelongsTo<Problem>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}
