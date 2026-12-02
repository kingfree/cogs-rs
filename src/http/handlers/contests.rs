use laravel::auth::{Auth, Authenticated};
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{ContestRound, ContestScore, ContestSeries, Problem, User};
use crate::support;

#[derive(Serialize)]
struct RankCell {
    problem_id: i64,
    score: i32,
}

#[derive(Serialize)]
struct RankRow {
    user: User,
    total: i32,
    cells: Vec<RankCell>,
}

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let settings = support::settings_map().await?;
    let viewer = auth.user().await?;
    let read_force = viewer.as_ref().map(|user| user.read_force).unwrap_or(0);
    let rounds = ContestRound::query()
        .with(ContestRound::series)
        .filter(ContestRound::read_force.le(read_force))
        .order_by(ContestRound::start_time.desc())
        .paginate(support::page_size(&settings))
        .await?;
    let now = support::unix_now();

    Ok(inertia::render("contests/Index", props! { rounds, now }))
}

pub async fn recent(auth: Auth<User>) -> laravel::Result<Page> {
    let now = support::unix_now();
    let viewer = auth.user().await?;
    let read_force = viewer.as_ref().map(|user| user.read_force).unwrap_or(0);
    let rounds = ContestRound::query()
        .with(ContestRound::series)
        .filter(ContestRound::read_force.le(read_force))
        .filter(ContestRound::end_time.gt(now as i32 - 7 * 24 * 3600))
        .order_by(ContestRound::start_time.desc())
        .limit(30)
        .get()
        .await?;
    Ok(inertia::render(
        "contests/Index",
        props! {
            rounds => None::<()>,
            recent => rounds,
            now,
        },
    ))
}

pub async fn show(auth: Auth<User>, round: ContestRound) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let round = ContestRound::query()
        .with(ContestRound::series)
        .find_or_fail(round.id)
        .await?;
    let privileged = match &viewer {
        Some(user) => support::can(user, support::PRI_VIEW_CONTEST).await?,
        None => false,
    };
    let read_force = viewer.as_ref().map(|user| user.read_force).unwrap_or(0);
    if round.read_force > read_force && !privileged {
        laravel::abort!(403);
    }
    if round.group_id > 0 && !privileged {
        match &viewer {
            Some(user) if support::group_allows(user, round.group_id).await? => {}
            _ => laravel::abort!(403),
        }
    }

    let now = support::unix_now();
    let started = now >= i64::from(round.start_time);
    let ended = now >= i64::from(round.end_time);
    // Before the start, everyone without the contest privilege sees the round shell but no
    // problems or scores, so the problem list cannot leak early.
    let hidden = !started && !privileged;

    let series = ContestSeries::find(round.series_id).await?;
    let problem_ids = if hidden {
        Vec::new()
    } else {
        series
            .as_ref()
            .and_then(|s| s.contains.as_ref())
            .map(|c| support::parse_ids(c))
            .unwrap_or_default()
    };
    let problems = if problem_ids.is_empty() {
        Vec::new()
    } else {
        Problem::query()
            .filter(Problem::id.is_in(&problem_ids))
            .order_by(Problem::id.asc())
            .get()
            .await?
    };

    // During the contest only the viewer's own rows are visible; the full scoreboard appears
    // after the end, or for someone with the contest privilege.
    let public_score = !hidden && round.show_score != 0 && (ended || privileged);
    let mut scores = if hidden {
        Vec::new()
    } else if public_score {
        ContestScore::query()
            .with(ContestScore::user)
            .filter(ContestScore::round_id.eq(round.id))
            .order_by(ContestScore::score.desc())
            .get()
            .await?
    } else if let Some(user) = &viewer {
        ContestScore::query()
            .with(ContestScore::user)
            .filter(ContestScore::round_id.eq(round.id) & ContestScore::user_id.eq(Some(user.id)))
            .order_by(ContestScore::score.desc())
            .get()
            .await?
    } else {
        Vec::new()
    };

    scores.retain(|score| problem_ids.contains(&score.problem_id));

    let mut rank: Vec<RankRow> = Vec::new();
    if public_score {
        for score in &scores {
            let Some(Some(user)) = score.user.try_loaded() else {
                continue;
            };
            if let Some(row) = rank.iter_mut().find(|row| row.user.id == user.id) {
                if let Some(cell) = row.cells.iter_mut().find(|cell| cell.problem_id == score.problem_id) {
                    if score.score > cell.score {
                        row.total += score.score - cell.score;
                        cell.score = score.score;
                    }
                } else {
                    row.cells.push(RankCell {
                        problem_id: score.problem_id,
                        score: score.score,
                    });
                    row.total += score.score;
                }
            } else {
                rank.push(RankRow {
                    user: user.clone(),
                    total: score.score,
                    cells: vec![RankCell {
                        problem_id: score.problem_id,
                        score: score.score,
                    }],
                });
            }
        }
        rank.sort_by_key(|row| std::cmp::Reverse(row.total));
    }

    let running = started && !ended;
    let status = round.status(now);
    let can_edit = match &viewer {
        Some(user) => support::can(user, support::PRI_EDIT_CONTEST).await?,
        None => false,
    };

    Ok(inertia::render(
        "contests/Show",
        props! {
            round,
            series,
            scores,
            rank,
            problems,
            now,
            problemIds => problem_ids,
            showScore => public_score,
            hidden,
            running,
            status,
            canSubmit => running && viewer.is_some(),
            canEdit => can_edit,
        },
    ))
}

pub async fn create_series(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    Ok(inertia::render(
        "contests/SeriesEdit",
        props! { series => None::<ContestSeries> },
    ))
}

pub async fn edit_series(Authenticated(user): Authenticated<User>, series: ContestSeries) -> laravel::Result<Page> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    Ok(inertia::render(
        "contests/SeriesEdit",
        props! { series => Some(series) },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SeriesForm {
    #[validate(required)]
    name: String,
    contains: Option<String>,
}

pub async fn store_series(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SeriesForm>,
) -> laravel::Result<Redirect> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    laravel::model::create!(ContestSeries {
        name: &form.name,
        contains: form.contains.as_deref(),
        owner_id: user.id,
    })
    .await?;
    Ok(Redirect::to("/contests"))
}

pub async fn update_series(
    Authenticated(user): Authenticated<User>,
    mut series: ContestSeries,
    Valid(form): Valid<SeriesForm>,
) -> laravel::Result<Redirect> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    laravel::model::update!(series {
        name: &form.name,
        contains: form.contains.as_deref(),
    })
    .await?;
    Ok(Redirect::to("/contests"))
}

pub async fn create_round(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    let series = ContestSeries::query().order_by(ContestSeries::id.desc()).get().await?;
    Ok(inertia::render(
        "contests/RoundEdit",
        props! { round => None::<ContestRound>, series },
    ))
}

pub async fn edit_round(Authenticated(user): Authenticated<User>, round: ContestRound) -> laravel::Result<Page> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    let series = ContestSeries::query().order_by(ContestSeries::id.desc()).get().await?;
    Ok(inertia::render(
        "contests/RoundEdit",
        props! { round => Some(round), series },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoundForm {
    #[validate(required)]
    series_id: i64,
    intro: Option<String>,
    #[serde(default)]
    start_time: i32,
    #[serde(default)]
    end_time: i32,
    #[serde(default)]
    show_score: i32,
    #[serde(default)]
    read_force: i32,
    #[serde(default)]
    group_id: i32,
}

pub async fn store_round(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<RoundForm>,
) -> laravel::Result<Redirect> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    let round = laravel::model::create!(ContestRound {
        series_id: form.series_id,
        intro: form.intro.as_deref(),
        start_time: form.start_time,
        end_time: form.end_time,
        show_score: form.show_score,
        read_force: form.read_force,
        group_id: form.group_id,
    })
    .await?;
    Ok(Redirect::to(format!("/contests/{}", round.id)))
}

pub async fn update_round(
    Authenticated(user): Authenticated<User>,
    mut round: ContestRound,
    Valid(form): Valid<RoundForm>,
) -> laravel::Result<Redirect> {
    if !support::can(&user, support::PRI_EDIT_CONTEST).await? {
        laravel::abort!(403);
    }
    laravel::model::update!(round {
        series_id: form.series_id,
        intro: form.intro.as_deref(),
        start_time: form.start_time,
        end_time: form.end_time,
        show_score: form.show_score,
        read_force: form.read_force,
        group_id: form.group_id,
    })
    .await?;
    Ok(Redirect::to(format!("/contests/{}", round.id)))
}

pub async fn export(auth: Auth<User>, round: ContestRound) -> laravel::Result<Download> {
    let viewer = auth.user().await?;
    let privileged = match &viewer {
        Some(user) => support::can(user, support::PRI_VIEW_CONTEST).await?,
        None => false,
    };
    let ended = support::unix_now() >= i64::from(round.end_time);
    if !privileged && (round.show_score == 0 || !ended) {
        laravel::abort!(403);
    }
    let scores = ContestScore::query()
        .with(ContestScore::user)
        .filter(ContestScore::round_id.eq(round.id))
        .order_by(ContestScore::score.desc())
        .get()
        .await?;
    let mut csv = String::from("user,problem_id,score,runtime,memory\n");
    for score in scores {
        let name = score
            .user
            .try_loaded()
            .and_then(|user| user.as_ref())
            .map(|user| user.username.clone())
            .unwrap_or_default();
        csv.push_str(&format!(
            "{},{},{},{},{}\n",
            name, score.problem_id, score.score, score.runtime, score.memory
        ));
    }
    Ok(Download::new(format!("contest-{}.csv", round.id), csv))
}
