use laravel::console::{Console, command};
use laravel::model::create;
use tokio::fs;

use crate::jobs::GradeSubmission;
use crate::models::{Problem, Submission, User, language_extension};
use crate::support;

/// Create a submission from a source file and grade it, or rejudge by id.
#[command("cogs:grade")]
pub async fn grade(
    /// Existing submission id to rejudge.
    #[arg(long)]
    submission: Option<i64>,
    /// Problem id (A+B is 1).
    #[arg(long, default_value_t = 1)]
    problem: i64,
    /// Path to source code. Creates a new submission when set.
    #[arg(long)]
    source: Option<String>,
    /// Language: 0=Pascal, 1=C, 2=C++, 4=Python.
    #[arg(long, default_value_t = 4)]
    language: i32,
    /// Owner user id for a new submission.
    #[arg(long, default_value_t = 173)]
    user: i64,
    console: &mut Console,
) -> laravel::Result<()> {
    let submission_id = if let Some(id) = submission {
        id
    } else {
        let source = source.ok_or_else(|| laravel::Error::msg("provide --source <file> or --submission <id>"))?;
        let problem = Problem::find_or_fail(problem).await?;
        let _user = User::find_or_fail(user).await?;
        let code = fs::read_to_string(&source).await?;

        let mut created = create!(Submission {
            problem_id: problem.id,
            user_id: user,
            language,
            result: "Pending",
            submitted_at: support::unix_now() as i32,
            ip: "local",
        })
        .await?;

        let ext = language_extension(language);
        let path = format!("storage/app/private/source/{}.{}", created.id, ext);
        fs::create_dir_all("storage/app/private/source").await?;
        fs::write(&path, code.as_bytes()).await?;
        laravel::model::update!(created {
            source_path: path.as_str(),
        })
        .await?;

        console.info(format!(
            "created submission {} for {} (lang {language})",
            created.id, problem.filename
        ));
        created.id
    };

    GradeSubmission { submission_id }.dispatch_sync().await?;

    let graded = Submission::find_or_fail(submission_id).await?;
    console.line(format!(
        "id={} accepted={} score={} runtime={}ms memory={}KB",
        graded.id, graded.accepted, graded.score, graded.runtime, graded.memory
    ));
    if let Some(result) = graded.result {
        console.line(result);
    }

    Ok(())
}
