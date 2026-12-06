//! Repeatable benchmarks for the hot paths: `cargo bench --bench perf`.
//!
//! The first section times pure helpers; the second boots the application on an in-memory
//! SQLite database, seeds a small data set and times the public routes end to end.

use std::hint::black_box;
use std::time::Instant;

use laravel::testing::prelude::*;

use app::jobs::compare::outputs_match;
use app::models::{Problem, Submission, User, result_details, result_letter_string, result_letters, result_summary};
use app::support;

/// Time `run` after a short warm-up and print the mean cost of one call.
fn measure(name: &str, rounds: u32, mut run: impl FnMut()) {
    for _ in 0..rounds / 10 + 1 {
        run();
    }
    let started = Instant::now();
    for _ in 0..rounds {
        run();
    }
    println!("{name:<40} {:>12.3?} /op", started.elapsed() / rounds);
}

fn pure_helpers() {
    println!("== pure helpers ==");
    let result = "AWAAT\n#1 AC 12ms 1KB\n#2 WA 13ms\n#3 AC 14ms\n#4 AC 15ms\n#5 TLE 16ms";
    let long = format!("{}\n{}", "A".repeat(20), "W".repeat(20));
    let output = "1 2 3\n4 5 6\n7 8 9\n";
    let expected = "1 2 3\n4 5 6\n7 8 9";

    measure("result_letters (5 points)", 200_000, || {
        black_box(result_letters(black_box(result)));
    });
    measure("result_letters (40 points)", 200_000, || {
        black_box(result_letters(black_box(&long)));
    });
    measure("result_details (5 points)", 200_000, || {
        black_box(result_details(black_box(result)));
    });
    measure("result_summary", 200_000, || {
        black_box(result_summary(black_box(result)));
    });
    measure("result_letter_string", 200_000, || {
        black_box(result_letter_string(black_box(result)));
    });
    measure("outputs_match token", 200_000, || {
        black_box(outputs_match(1, black_box(output), black_box(expected)));
    });
    measure("outputs_match byte", 200_000, || {
        black_box(outputs_match(2, black_box(output), black_box(expected)));
    });
    measure("support::parse_ids", 200_000, || {
        black_box(support::parse_ids(black_box("1,2,3,4,5,6,7,8,9,10")));
    });
    measure("support::has_privilege", 200_000, || {
        black_box(support::has_privilege(false, black_box(&[11, 12, 13]), 11));
    });
    measure("support::md5_hex", 200_000, || {
        black_box(support::md5_hex(black_box("cogs")));
    });
    measure("support::xml_items (2 items)", 100_000, || {
        black_box(support::xml_items(black_box("<item>a</item><problem>b</problem>")));
    });
}

/// Seed enough rows that the list queries do real work.
async fn seed() {
    let author = laravel::model::create!(User {
        username: "bench",
        name: "Bench",
        email: "bench@example.com",
        password: "password",
        is_admin: true,
    })
    .await
    .expect("user is created");

    let mut problems = Vec::new();
    for index in 0..200 {
        problems.push(
            laravel::model::create!(Problem {
                name: format!("Bench problem {index}"),
                filename: format!("bench{index}"),
                detail: Some("A benchmark problem with a **markdown** body."),
                author_id: author.id,
                submittable: true,
                time_limit: 1000,
                plugin: 1,
                data_count: 5,
                difficulty: index % 10,
                added_at: 0,
            })
            .await
            .expect("problem is created"),
        );
    }

    for index in 0..1000 {
        let problem = &problems[index % problems.len()];
        laravel::model::create!(Submission {
            problem_id: problem.id,
            user_id: Some(author.id),
            language: 2,
            result: Some("AAAAA\n#1 AC 1ms"),
            score: 100,
            accepted: 1,
            submitted_at: 1,
        })
        .await
        .expect("submission is created");
    }
}

async fn measure_route(app: &Application, path: &str, rounds: u32) {
    for _ in 0..5 {
        app.get(path).await.assert_ok();
    }
    let started = Instant::now();
    for _ in 0..rounds {
        app.get(path).await.assert_ok();
    }
    println!("{path:<40} {:>12.3?} /req", started.elapsed() / rounds);
}

async fn routes(app: &Application) {
    println!();
    println!("== routes (200 problems, 1000 submissions, in-memory SQLite) ==");
    for path in [
        "/",
        "/problems",
        "/submissions",
        "/comments",
        "/contests",
        "/pages",
        "/users",
        "/help",
        "/api/version",
    ] {
        measure_route(app, path, 100).await;
    }
}

fn main() {
    pure_helpers();
    laravel::testing::__run(async {
        let app = app::testing::create();
        app.scope(async || {
            app.boot().await.expect("the benchmark application boots");
            seed().await;
            routes(&app).await;
        })
        .await;
    });
}
