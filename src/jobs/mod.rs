mod checker;
pub mod compare;
mod grade_submission;
mod sandbox;
mod toolchain;
pub mod wsl;

pub use grade_submission::{GradeOutcome, GradeSubmission, evaluate};
