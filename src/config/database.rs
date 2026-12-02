use std::collections::BTreeMap;

use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    // Tests refresh a private copy of the database for every test. On Windows a file-backed
    // SQLite connection can't be turned back into a URL by tests' refresh check (the drive-colon
    // path is parsed as a port), so testing uses a fresh in-memory database instead.
    if env.get::<String>("APP_ENV").as_deref() == Some("testing") {
        return Database {
            default: "sqlite".into(),
            connections: BTreeMap::from([(
                "sqlite".to_string(),
                ConnectionConfig::sqlite(laravel::db::sqlx::sqlite::SqliteConnectOptions::new()),
            )]),
        };
    }

    Database::from_env(env)
}
