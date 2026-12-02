mod grade;
mod grader;
mod import;
mod inspire;
mod site_copy;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
