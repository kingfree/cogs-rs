use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DB_MAX_CONNECTIONS", "1"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        // `refresh_database` can't probe a file-backed SQLite URL on Windows, so tests use a
        // fresh in-memory database and migrate it when the application boots instead.
        .booted(|app| async move {
            use laravel_database::db::migrations::Migrator;

            let migrations = app.resolve::<laravel::db::Migrations>().await?;
            let connection = laravel::db::default_connection()?;
            Migrator {
                connection,
                migrations: &migrations,
            }
            .migrate(|_| {})
            .await?;

            Ok::<_, laravel::Error>(())
        })
}
