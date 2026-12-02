use laravel::testing::prelude::*;

use app::models::{Problem, Submission, User};

async fn boot(app: &Application) {
    app.boot().await.expect("the test application boots");
}

async fn user(name: &str, admin: bool) -> User {
    laravel::model::create!(User {
        username: name,
        name: name,
        email: format!("{name}@example.com"),
        password: "password",
        is_admin: admin,
    })
    .await
    .expect("user is created")
}

fn register_body(captcha: &str) -> serde_json::Value {
    serde_json::json!({
        "username": "newbie",
        "name": "Newbie",
        "email": "newbie@example.com",
        "password": "secret123",
        "password_confirmation": "secret123",
        "accept": "1",
        "captcha": captcha,
    })
}

#[laravel::test]
async fn registration_needs_the_arithmetic_captcha(app: Application) {
    boot(&app).await;

    let form = app.get("/register?accept=1").await;
    app.post("/register")
        .with_cookies_from(&form)
        .form(register_body("wrong"))
        .await
        .assert_invalid(&["captcha"]);

    let form = app.get("/register?accept=1").await;
    let answer = form
        .session("register_captcha")
        .and_then(|value| value.as_str().map(str::to_owned))
        .expect("the form stores a captcha answer");
    app.post("/register")
        .with_cookies_from(&form)
        .form(register_body(&answer))
        .await
        .assert_redirect();
}

#[laravel::test]
async fn clear_records_removes_only_orphan_sources(app: Application) {
    boot(&app).await;
    let admin = user("admin", true).await;

    let dir = std::env::temp_dir().join(format!("cogs-src-{}", app::support::unix_now()));
    std::fs::create_dir_all(&dir).expect("source dir exists");
    unsafe { std::env::set_var("COGS_SOURCE_DIR", &dir) };
    let orphan = dir.join("999999.py");
    std::fs::write(&orphan, "print(1)").expect("orphan file is written");

    app.post("/admin/clear-records")
        .acting_as(&admin)
        .form(serde_json::json!({ "confirm": "CLEAR" }))
        .await
        .assert_redirect();

    assert!(!orphan.exists());
    app.assert_database_count("submissions", 0).await;
    unsafe { std::env::remove_var("COGS_SOURCE_DIR") };
}

#[laravel::test]
async fn privilege_codes_reach_admin_pages(app: Application) {
    boot(&app).await;
    let operator = user("operator", false).await;
    laravel::model::create!(app::models::Privilege {
        user_id: Some(operator.id),
        privilege: app::support::PRI_MANAGE_GRADER,
        enabled: true,
    })
    .await
    .expect("privilege is created");

    app.get("/admin/graders").acting_as(&operator).await.assert_ok();
    app.get("/admin/settings").acting_as(&operator).await.assert_forbidden();
}

#[laravel::test]
async fn restricted_problem_submissions_stay_out_of_public_lists(app: Application) {
    boot(&app).await;
    let author = user("author", true).await;
    let problem = laravel::model::create!(Problem {
        name: "Hidden",
        filename: "hidden",
        author_id: author.id,
        read_force: 99,
        submittable: false,
        time_limit: 1000,
        added_at: 0,
    })
    .await
    .expect("problem is created");
    laravel::model::create!(Submission {
        problem_id: problem.id,
        user_id: Some(author.id),
        language: 2,
        result: Some("AAAAAAAAAA"),
        score: 100,
        accepted: 1,
        submitted_at: 1,
    })
    .await
    .expect("submission is created");

    app.get("/submissions").await.assert_dont_see_html("Hidden");
}

#[laravel::test]
async fn an_admin_can_recalculate_ranks(app: Application) {
    boot(&app).await;
    let admin = user("rankadmin", true).await;
    app.post("/admin/rank/recalculate")
        .acting_as(&admin)
        .await
        .assert_redirect();
}
#[laravel::test]
async fn an_admin_can_edit_a_user(app: Application) {
    boot(&app).await;
    let admin = user("editadmin", true).await;
    let target = user("target", false).await;

    app.post(format!("/admin/users/{}", target.id))
        .acting_as(&admin)
        .header("content-type", "application/x-www-form-urlencoded")
        .body("name=Renamed&email=renamed%40example.com&real_name=%E7%9C%9F%E5%90%8D&memo=note&read_force=7&group_id=1")
        .await
        .assert_redirect();

    app.assert_database_has(
        "users",
        serde_json::json!({ "id": target.id, "name": "Renamed", "read_force": 7 }),
    )
    .await;
}

#[laravel::test]
async fn an_upcoming_contest_hides_its_problems(app: Application) {
    boot(&app).await;
    let owner = user("contestowner", true).await;
    let series = laravel::model::create!(app::models::ContestSeries {
        name: "Upcoming",
        owner_id: owner.id,
        contains: Some("1".to_string()),
    })
    .await
    .expect("series is created");
    let now = app::support::unix_now();
    let round = laravel::model::create!(app::models::ContestRound {
        series_id: series.id,
        start_time: i32::try_from(now).unwrap_or(0) + 3600,
        end_time: i32::try_from(now).unwrap_or(0) + 7200,
        show_score: 1,
        read_force: 0,
        group_id: 0,
    })
    .await
    .expect("round is created");

    app.get(format!("/contests/{}", round.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("hidden", true);
}
