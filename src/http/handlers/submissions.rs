use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use tokio::fs;

use crate::jobs::GradeSubmission;
use crate::models::{
    Comment, ContestRound, ContestScore, ContestSeries, Problem, Submission, User, language_extension, language_name,
};
use crate::policies::ProblemPolicy;
use crate::support;

#[laravel::query]
#[derive(serde::Serialize)]
pub struct SubmissionFilters {
    pub uid: Option<i64>,
    pub pid: Option<i64>,
    pub language: Option<i32>,
    pub display: Option<String>,
    pub result: Option<String>,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<SubmissionFilters>) -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    let viewer = auth.user().await?;
    let read_force = viewer.as_ref().map(|user| user.read_force).unwrap_or(0);
    let mut query = Submission::query().with(Submission::problem).with(Submission::user);
    if !viewer.as_ref().is_some_and(|user| user.is_admin) {
        query = query.filter(
            Submission::problem_id.is_in(
                laravel::db::table("problems")
                    .select(["id"])
                    .filter(laravel::db::col("read_force").le(read_force)),
            ),
        );
    }
    if let Some(uid) = filters.uid {
        query = query.filter(Submission::user_id.eq(uid));
    }
    if let Some(pid) = filters.pid {
        query = query.filter(Submission::problem_id.eq(pid));
    }
    if let Some(language) = filters.language {
        query = query.filter(Submission::language.eq(language));
    }
    if filters.display.as_deref() == Some("ac") {
        query = query.filter(Submission::accepted.eq(1));
    }
    if let Some(result) = filters.result.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(Submission::result.contains(result));
    }

    let submissions = query
        .order_by(Submission::id.desc())
        .paginate(support::page_size(&settings))
        .await?;

    Ok(inertia::render(
        "submissions/Index",
        props! { submissions, filters => filters },
    ))
}

pub async fn show(auth: Auth<User>, submission: Submission) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let submission = Submission::query()
        .with(Submission::problem)
        .with(Submission::user)
        .find_or_fail(submission.id)
        .await?;

    let read_force = viewer.as_ref().map(|user| user.read_force).unwrap_or(0);
    if submission.problem.read_force > read_force && !viewer.as_ref().is_some_and(|user| user.is_admin) {
        laravel::abort!(403);
    }

    let mut can_view_code = viewer
        .as_ref()
        .is_some_and(|user| user.is_admin || Some(user.id) == submission.user_id);
    let mut can_rejudge = viewer.as_ref().is_some_and(|user| user.is_admin);
    let mut can_view_user = viewer.as_ref().is_some_and(|user| user.is_admin);
    if let Some(user) = &viewer {
        if !can_view_code {
            // The original site also opens code when the author ticked "show code" in a comment,
            // or when the viewer has an accepted solution to the same problem.
            can_view_code = support::can(user, support::PRI_VIEW_CODE).await?
                || Comment::query()
                    .filter(
                        Comment::user_id.eq(submission.user_id)
                            & Comment::problem_id.eq(Some(submission.problem_id))
                            & Comment::show_code.eq(true),
                    )
                    .exists()
                    .await?
                || Submission::query()
                    .filter(
                        Submission::user_id.eq(Some(user.id))
                            & Submission::problem_id.eq(submission.problem_id)
                            & Submission::accepted.eq(1),
                    )
                    .exists()
                    .await?;
        }
        if !can_rejudge {
            can_rejudge = Some(user.id) == submission.user_id || support::can(user, support::PRI_TEST_PROBLEM).await?;
        }
        can_view_user = can_view_user || support::can(user, support::PRI_VIEW_USER).await?;
    }

    let language = language_name(submission.language);
    let mut source_missing = false;
    let source = if can_view_code {
        match &submission.source_path {
            Some(path) => match fs::read_to_string(path).await {
                Ok(text) => Some(text),
                Err(_) => {
                    let fallback = format!(
                        "{}/{}.{}",
                        support::source_dir(),
                        submission.id,
                        language_extension(submission.language)
                    );
                    let text = fs::read_to_string(&fallback).await.ok();
                    source_missing = text.is_none();
                    text
                }
            },
            None => {
                source_missing = true;
                None
            }
        }
    } else {
        None
    };

    Ok(inertia::render(
        "submissions/Show",
        props! {
            submission,
            source,
            sourceMissing => source_missing,
            languageName => language,
            canViewCode => can_view_code,
            canViewUser => can_view_user,
            canRejudge => can_rejudge,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewSubmission {
    #[validate(required)]
    language: i32,
    #[validate(required)]
    source: String,
    contest_id: Option<i64>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    problem: Problem,
    form: ValidRequest<NewSubmission>,
) -> laravel::Result<Redirect> {
    user.authorize(ProblemPolicy::submit, &problem).await?;
    if let Some(contest_id) = form.contest_id {
        validate_contest(contest_id, &problem, &user).await?;
    }

    let ip = form.request().ip().to_string();
    let mut submission = create!(Submission {
        problem_id: problem.id,
        user_id: Some(user.id),
        language: form.language,
        result: "Pending",
        submitted_at: support::unix_now() as i32,
        ip: ip.as_str(),
    })
    .await?;

    let ext = language_extension(form.language);
    let source_dir = support::source_dir();
    let path = format!("{source_dir}/{}.{}", submission.id, ext);
    fs::create_dir_all(&source_dir).await?;
    fs::write(&path, form.source.as_bytes()).await?;

    laravel::model::update!(submission {
        source_path: path.as_str(),
    })
    .await?;

    if let Some(mut owner) = User::find(user.id).await? {
        laravel::model::update!(owner {
            submitted: owner.submitted + 1
        })
        .await?;
    }
    let mut problem = problem;
    laravel::model::update!(problem {
        submit_count: problem.submit_count + 1
    })
    .await?;

    record_contest_score(form.contest_id, &problem, &user, &submission).await?;

    GradeSubmission {
        submission_id: submission.id,
    }
    .dispatch()
    .await?;

    Ok(Redirect::to(format!("/submissions/{}", submission.id)))
}

pub async fn rejudge(Authenticated(user): Authenticated<User>, submission: Submission) -> laravel::Result<Redirect> {
    if Some(user.id) != submission.user_id && !support::can(&user, support::PRI_TEST_PROBLEM).await? {
        laravel::abort!(403);
    }
    GradeSubmission {
        submission_id: submission.id,
    }
    .dispatch()
    .await?;
    Ok(Redirect::to(format!("/submissions/{}", submission.id)))
}

/// A contest submission must name a running round that contains the problem and is open to the
/// user's group. Untargeted submissions never write contest scores; the original site only
/// recorded a score when the user submitted from the contest page.
async fn validate_contest(contest_id: i64, problem: &Problem, user: &User) -> laravel::Result<ContestRound> {
    let Some(round) = ContestRound::query()
        .with(ContestRound::series)
        .filter(ContestRound::id.eq(contest_id))
        .first()
        .await?
    else {
        laravel::validation::invalid!(contest_id => "比赛不存在。");
    };
    let now = support::unix_now();
    if now < i64::from(round.start_time) {
        laravel::validation::invalid!(contest_id => "比赛尚未开始。");
    }
    if now >= i64::from(round.end_time) {
        laravel::validation::invalid!(contest_id => "比赛已经结束。");
    }
    if round.read_force > user.read_force {
        laravel::validation::invalid!(contest_id => "你没有该场比赛的参与权限。");
    }
    if round.group_id > 0
        && !support::can(user, support::PRI_VIEW_CONTEST).await?
        && !support::group_allows(user, round.group_id).await?
    {
        laravel::validation::invalid!(contest_id => "你的分组不在本场比赛的开放范围内。");
    }
    let Some(series) = ContestSeries::find(round.series_id).await? else {
        laravel::validation::invalid!(contest_id => "比赛系列不存在。");
    };
    if !support::contains_id(series.contains.as_deref().unwrap_or_default(), problem.id) {
        laravel::validation::invalid!(contest_id => "该题目不属于这场比赛。");
    }
    Ok(round)
}

async fn record_contest_score(
    contest_id: Option<i64>,
    problem: &Problem,
    user: &User,
    submission: &Submission,
) -> laravel::Result<()> {
    let Some(contest_id) = contest_id else {
        return Ok(());
    };
    let round = validate_contest(contest_id, problem, user).await?;
    if let Some(mut existing) = ContestScore::query()
        .filter(
            ContestScore::round_id.eq(round.id)
                & ContestScore::user_id.eq(Some(user.id))
                & ContestScore::problem_id.eq(problem.id),
        )
        .first()
        .await?
    {
        laravel::model::update!(existing {
            submitted_at: submission.submitted_at,
            language: submission.language,
            result: "Pending",
        })
        .await?;
    } else {
        create!(ContestScore {
            round_id: round.id,
            user_id: Some(user.id),
            problem_id: problem.id,
            submitted_at: submission.submitted_at,
            language: submission.language,
            result: "Pending",
        })
        .await?;
    }
    Ok(())
}
