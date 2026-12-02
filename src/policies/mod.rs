use laravel::auth::policy;

use crate::models::User;
use crate::support;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_admin
    }
}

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

    pub fn update(user: &User, problem: &crate::models::Problem) -> bool {
        user.is_admin || user.id == problem.author_id
    }

    pub fn view_data(user: &User) -> bool {
        user.is_admin
    }

    pub fn view_code(user: &User) -> bool {
        user.is_admin
    }
}

pub fn allows(user: &User, codes: &[i32], need: i32) -> bool {
    support::has_privilege(user.is_admin, codes, need)
}
