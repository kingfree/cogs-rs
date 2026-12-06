use laravel::auth::policy;

use crate::models::User;

pub struct ProblemPolicy;

#[policy]
impl ProblemPolicy {
    pub fn view(user: Option<&User>, problem: &crate::models::Problem) -> bool {
        if problem.submittable && problem.read_force <= 0 {
            return true;
        }
        user.is_some_and(|user| user.is_admin || user.id == problem.author_id || user.read_force >= problem.read_force)
    }

    pub fn submit(user: &User, problem: &crate::models::Problem) -> bool {
        user.is_admin || user.id == problem.author_id || (problem.submittable && user.read_force >= problem.read_force)
    }
}
