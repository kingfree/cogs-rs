use laravel::testing::prelude::*;

use app::models::{Comment, ContestRound, ContestSeries, Privilege, Problem, User};

async fn boot(app: &Application) {
    app.boot().await.expect("the test application boots");
}

async fn admin() -> User {
    laravel::model::create!(User {
        username: "admin",
        name: "Admin",
        email: "admin@example.com",
        password: "password",
        is_admin: true,
    })
    .await
    .expect("admin user is created")
}

#[laravel::test]
async fn problem_page_survives_a_comment_from_a_deleted_user(app: Application) {
    boot(&app).await;

    let author = admin().await;
    let problem = laravel::model::create!(Problem {
        name: "A + B",
        filename: "aplusb",
        detail: "<p>Add two numbers.</p>",
        author_id: author.id,
        time_limit: 1000,
        submittable: true,
        group_id: 0,
        added_at: 0,
    })
    .await
    .expect("problem is created");

    laravel::model::create!(Comment {
        problem_id: Some(problem.id),
        user_id: Some(999_999),
        detail: Some("old comment"),
        posted_at: 0,
    })
    .await
    .expect("comment is created");

    app.get(format!("/problems/{}", problem.id)).await.assert_ok();
    app.get("/comments").await.assert_ok();
}

#[laravel::test]
async fn contest_pages_bind_the_round_route_parameter(app: Application) {
    boot(&app).await;

    let owner = admin().await;
    let series = laravel::model::create!(ContestSeries {
        name: "Weekly",
        owner_id: owner.id,
    })
    .await
    .expect("series is created");
    let round = laravel::model::create!(ContestRound {
        series_id: series.id,
        start_time: 0,
        end_time: 1,
        show_score: 1,
        read_force: 0,
        group_id: 0,
    })
    .await
    .expect("round is created");

    app.get(format!("/contests/{}", round.id)).await.assert_ok();
    app.get(format!("/contests/{}/export", round.id)).await.assert_ok();
}

#[laravel::test]
async fn admin_privileges_page_hides_privileges_of_deleted_users(app: Application) {
    boot(&app).await;

    let admin = admin().await;
    laravel::model::create!(Privilege {
        user_id: Some(999_999),
        privilege: 11,
        enabled: true,
    })
    .await
    .expect("privilege is created");

    app.get("/admin/privileges").acting_as(&admin).await.assert_ok();
}

#[laravel::test]
async fn an_admin_can_log_in_and_reach_the_console(app: Application) {
    boot(&app).await;
    let admin = admin().await;

    let signed_in = app
        .post("/login")
        .form(serde_json::json!({ "username": admin.username, "password": "password" }))
        .await;
    println!(
        "LOGIN status={:?} location={:?} session_cookie={:?}",
        signed_in.status(),
        signed_in.header("location"),
        signed_in.cookie("cogs_session")
    );
    signed_in.assert_redirect();

    for path in [
        "/admin",
        "/admin/settings",
        "/admin/graders",
        "/admin/groups",
        "/admin/categories",
        "/admin/login-logs",
        "/admin/clear-records",
        "/settings",
        "/mail",
    ] {
        app.get(path).with_cookies_from(&signed_in).await.assert_ok();
    }
}
