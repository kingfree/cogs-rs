use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Grader {
    pub id: i64,
    pub address: String,
    pub memo: Option<String>,
    #[default]
    pub enabled: bool,
    #[default]
    pub priority: i32,
    pub last_heartbeat_at: Option<i32>,
    pub pid: Option<i32>,
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Grader {
    pub fn online(&self) -> bool {
        if !self.enabled {
            return false;
        }
        let Some(beat) = self.last_heartbeat_at else {
            return false;
        };
        crate::support::unix_now() - i64::from(beat) <= 15
    }
}
