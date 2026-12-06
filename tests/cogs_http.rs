use laravel::queue;
use laravel::testing::prelude::*;

use app::jobs::GradeSubmission;
use app::models::{ContestRound, ContestScore, ContestSeries, Mail, Page, Problem, User};
use app::support;

async fn boot(app: &Application) {
    app.boot().await.expect("the test application boots");
}

async fn user(name: &str, admin: bool) -> User {
    laravel::model::create!(User {
        username: name,
        name,
        email: format!("{name}@example.com"),
        password: "password",
        is_admin: admin,
    })
    .await
    .expect("user is created")
}

async fn problem(author: &User, filename: &str, submittable: bool, read_force: i32) -> Problem {
    laravel::model::create!(Problem {
        name: format!("Problem {filename}"),
        filename,
        author_id: author.id,
        submittable,
        read_force,
        time_limit: 1000,
        plugin: 1,
        data_count: 1,
        added_at: 0,
    })
    .await
    .expect("problem is created")
}

#[laravel::test]
async fn guests_can_browse_the_public_pages(app: Application) {
    boot(&app).await;
    for path in [
        "/",
        "/problems",
        "/submissions",
        "/comments",
        "/help",
        "/contests",
        "/contests/recent",
        "/pages",
        "/users",
        "/api/version",
        "/up",
    ] {
        app.get(path).await.assert_ok();
    }
    app.get("/problems/random").await.assert_redirect();
}

#[laravel::test]
async fn private_pages_and_unknown_routes_are_closed(app: Application) {
    boot(&app).await;
    for path in ["/admin", "/admin/settings", "/admin/privileges", "/settings", "/mail"] {
        assert!(!app.get(path).await.status().is_success(), "{path} must not be public");
    }
    app.get("/no-such-page").await.assert_not_found();
}

#[laravel::test]
async fn a_problem_needs_read_force_to_be_seen(app: Application) {
    boot(&app).await;
    let author = user("author", true).await;
    let hidden = problem(&author, "hidden", false, 99).await;

    app.get(format!("/problems/{}", hidden.id)).await.assert_forbidden();
    app.get(format!("/problems/{}", hidden.id))
        .acting_as(&author)
        .await
        .assert_ok();
}

#[laravel::test]
async fn a_problem_round_trips_through_xml_export_and_import(app: Application) {
    boot(&app).await;
    let admin = user("xmladmin", true).await;
    let filename = format!("xml-{}", support::unix_now());
    let source = problem(&admin, &filename, false, 0).await;

    let export = app
        .get(format!("/problems/{}/export.xml", source.id))
        .acting_as(&admin)
        .await;
    export.assert_ok();
    let xml = export.text();
    assert!(xml.contains(&format!("<filename>{filename}</filename>")), "{xml}");

    let copy = xml
        .replace(
            &format!("<filename>{filename}</filename>"),
            &format!("<filename>{filename}-copy</filename>"),
        )
        .replace(&format!("Problem {filename}"), &format!("Problem {filename} copy"));
    app.post("/problems/import")
        .acting_as(&admin)
        .form(serde_json::json!({ "xml": copy }))
        .await
        .assert_redirect();
    app.assert_database_count("problems", 2).await;

    // Re-importing the same problem must be rejected instead of hitting the unique index.
    app.post("/problems/import")
        .acting_as(&admin)
        .form(serde_json::json!({ "xml": xml }))
        .await
        .assert_invalid(&["xml"]);

    for name in [filename.clone(), format!("{filename}-copy")] {
        let _ = std::fs::remove_dir_all(format!("storage/app/problems/{name}"));
    }
}

#[laravel::test]
async fn a_submission_is_stored_and_queued(app: Application) {
    boot(&app).await;
    let queue = queue::fake();
    let author = user("submitter", false).await;
    let target = problem(&author, "queue-me", true, 0).await;

    app.post(format!("/problems/{}/submissions", target.id))
        .acting_as(&author)
        .form(serde_json::json!({ "language": "4", "source": "print(1)" }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "submissions",
        serde_json::json!({
            "problem_id": target.id,
            "language": 4,
            "result": "Pending",
        }),
    )
    .await;
    queue.assert_pushed_where::<GradeSubmission>(|job| job.submission_id > 0);
}

#[laravel::test]
async fn mail_is_visible_only_to_its_sender_and_recipient(app: Application) {
    boot(&app).await;
    let sender = user("sender", false).await;
    let recipient = user("recipient", false).await;
    let stranger = user("stranger", false).await;

    app.post("/mail")
        .acting_as(&sender)
        .form(serde_json::json!({ "to": "recipient", "title": "Hi", "body": "Hello" }))
        .await
        .assert_redirect();
    app.post("/mail")
        .acting_as(&sender)
        .form(serde_json::json!({ "to": "nobody", "title": "Hi", "body": "Hello" }))
        .await
        .assert_invalid(&["to"]);

    let mail = Mail::query()
        .first()
        .await
        .expect("mail query")
        .expect("mail is stored");
    app.get(format!("/mail/{}", mail.id))
        .acting_as(&recipient)
        .await
        .assert_ok();
    app.get(format!("/mail/{}", mail.id))
        .acting_as(&stranger)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn a_finished_contest_publishes_its_scoreboard(app: Application) {
    boot(&app).await;
    let owner = user("contestowner", true).await;
    let target = problem(&owner, "contest-task", true, 0).await;
    let now = support::unix_now() as i32;
    let series = laravel::model::create!(ContestSeries {
        name: "Finished",
        owner_id: owner.id,
        contains: Some(target.id.to_string()),
    })
    .await
    .expect("series is created");
    let round = laravel::model::create!(ContestRound {
        series_id: series.id,
        start_time: now - 7200,
        end_time: now - 3600,
        show_score: 1,
        read_force: 0,
        group_id: 0,
    })
    .await
    .expect("round is created");
    laravel::model::create!(ContestScore {
        round_id: round.id,
        user_id: Some(owner.id),
        problem_id: target.id,
        submitted_at: now - 4000,
        score: 100,
        result: Some("A"),
    })
    .await
    .expect("score is created");

    app.get(format!("/contests/{}", round.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("showScore", true);
    app.get(format!("/contests/{}/export", round.id)).await.assert_ok();
}

#[laravel::test]
async fn a_page_that_needs_read_force_is_hidden_from_guests(app: Application) {
    boot(&app).await;
    let admin = user("pageadmin", true).await;
    let page = laravel::model::create!(Page {
        user_id: admin.id,
        title: "Secret",
        body: "hidden",
        read_force: 99,
        group_id: 0,
        posted_at: 0,
        edited_at: 0,
    })
    .await
    .expect("page is created");

    app.get(format!("/pages/{}", page.id)).await.assert_forbidden();
    app.get("/pages").await.assert_ok();
    app.get(format!("/pages/{}", page.id))
        .acting_as(&admin)
        .await
        .assert_ok();
}
