use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct ContestSeries {
    pub id: i64,
    pub name: String,
    pub contains: Option<String>,
    #[default]
    pub owner_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "owner_id")]
    pub owner: BelongsTo<User>,
    #[has_many(foreign_key = "series_id")]
    pub rounds: HasMany<ContestRound>,
}

#[model]
pub struct ContestRound {
    pub id: i64,
    pub series_id: i64,
    pub intro: Option<String>,
    #[default]
    pub start_time: i32,
    #[default]
    pub end_time: i32,
    #[default]
    pub show_score: i32,
    #[default]
    pub read_force: i32,
    #[default]
    pub group_id: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "series_id")]
    pub series: BelongsTo<ContestSeries>,
    #[has_many(foreign_key = "round_id")]
    pub scores: HasMany<ContestScore>,
}

impl ContestRound {
    pub fn status(&self, now: i64) -> &'static str {
        if now < i64::from(self.start_time) {
            "upcoming"
        } else if now < i64::from(self.end_time) {
            "running"
        } else {
            "ended"
        }
    }
}

#[model]
pub struct ContestScore {
    pub id: i64,
    pub round_id: i64,
    pub user_id: Option<i64>,
    pub problem_id: i64,
    #[default]
    pub submitted_at: i32,
    #[default]
    pub language: i32,
    #[default]
    pub score: i32,
    pub result: Option<String>,
    #[default]
    pub memory: i32,
    #[default]
    pub runtime: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "round_id")]
    pub round: BelongsTo<ContestRound>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
