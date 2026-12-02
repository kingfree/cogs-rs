use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

use crate::models::{ContestRound, Page as CmsPage, Problem, Submission, User};
use crate::support;

pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let now = support::unix_now();
    let settings = support::settings_map().await?;
    let site_name = settings
        .get("global_sitename")
        .cloned()
        .unwrap_or_else(|| "COGS".into());
    let bulletin = settings.get("global_bulletin").cloned();
    let head = settings.get("global_head").cloned();
    let index_html = settings.get("global_index").cloned();
    let tail = settings.get("global_tail").cloned();
    let problem_limit = support::setting_int(&settings, "index_problem_size", 12);
    let submit_limit = support::setting_int(&settings, "index_submit_size", 12);
    let submit_score = support::setting_int(&settings, "index_submit_score", 0);
    let rank_limit = support::rank_size(&settings);

    let problems = Problem::query()
        .filter(Problem::submittable.eq(true))
        .order_by(Problem::id.desc())
        .limit(problem_limit as u64)
        .get()
        .await?;

    let submissions = Submission::query()
        .with(Submission::problem)
        .with(Submission::user)
        .filter(Submission::score.ge(submit_score as i32))
        .order_by(Submission::id.desc())
        .limit(submit_limit as u64)
        .get()
        .await?;

    let pages = CmsPage::query()
        .order_by(CmsPage::edited_at.desc())
        .limit(6)
        .get()
        .await?;

    let horizon = now + 2 * 60 * 60;
    let contests = ContestRound::query()
        .with(ContestRound::series)
        .filter(ContestRound::end_time.gt(now as i32) & ContestRound::start_time.lt(horizon as i32))
        .order_by(ContestRound::start_time.asc())
        .limit(8)
        .get()
        .await?;

    let rank = User::query()
        .order_by(User::grade.desc())
        .limit(rank_limit)
        .get()
        .await?;

    let user = auth.user().await?;
    let pending = if let Some(current) = &user {
        if current.is_admin {
            Problem::query()
                .filter(Problem::submittable.eq(false))
                .order_by(Problem::id.desc())
                .limit(5)
                .get()
                .await?
        } else {
            Problem::query()
                .filter(Problem::author_id.eq(current.id) & Problem::submittable.eq(false))
                .order_by(Problem::id.desc())
                .limit(8)
                .get()
                .await?
        }
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "Home",
        props! {
            siteName => site_name,
            bulletin,
            indexHead => head,
            indexHtml => index_html,
            tail,
            problems => problems,
            submissions => submissions,
            pages => pages,
            contests => contests,
            rank => rank,
            pending => pending,
            now => now,
            me => user,
        },
    ))
}

pub async fn help() -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    let body = settings
        .get("global_help")
        .cloned()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| crate::site_copy::HELP.into());
    let title = settings
        .get("global_sitename")
        .cloned()
        .unwrap_or_else(|| "COGS".into());

    Ok(inertia::render("help/Show", props! { title, body }))
}
