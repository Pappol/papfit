use std::{borrow::Cow, path::Path};

use axum::{
    body::Body,
    http::{Request, StatusCode},
    response::Response,
};
use http_body_util::BodyExt;
use papfit::{AppState, Example, app, backup, db};
use serde_json::Value;
use sqlx::{
    SqlSafeStr, SqlitePool,
    migrate::{Migration, MigrationType, Migrator},
};
use tempfile::TempDir;
use tower::ServiceExt;

async fn state(dir: &TempDir) -> AppState {
    AppState {
        pool: db::open(&dir.path().join("papfit.db")).await.unwrap(),
        backup_dir: dir.path().join("backups"),
        example: Example::default(),
    }
}

async fn send(state: &AppState, method: &str, path: &str) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .unwrap();
    app(state.clone()).oneshot(request).await.unwrap()
}

async fn json(response: Response) -> Value {
    let body = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn health_reports_the_newest_backup() {
    let dir = TempDir::new().unwrap();
    let state = state(&dir).await;

    let response = send(&state, "GET", "/api/v1/health").await;
    assert_eq!(response.status(), StatusCode::OK);
    let health = json(response).await;
    assert_eq!(health["healthy"], true);
    assert_eq!(health["last_backup_at"], Value::Null);
    assert_eq!(health["backup_overdue"], true);

    let backup = backup::create(&state.pool, &state.backup_dir, backup::Kind::Manual)
        .await
        .unwrap();
    let health = json(send(&state, "GET", "/api/v1/health").await).await;
    let listed = backup::list(&state.backup_dir).unwrap();
    assert_eq!(listed[0].path, backup.path);
    assert_eq!(health["last_backup_at"], listed[0].taken_at.to_string());
    assert_eq!(health["backup_overdue"], false);
}

#[tokio::test]
async fn health_fails_without_a_database() {
    let dir = TempDir::new().unwrap();
    let state = state(&dir).await;
    state.pool.close().await;

    let response = send(&state, "GET", "/api/v1/health").await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json(response).await["healthy"], false);
}

#[tokio::test]
async fn openapi_describes_the_health_endpoint() {
    let dir = TempDir::new().unwrap();
    let openapi = json(send(&state(&dir).await, "GET", "/api/openapi.json").await).await;
    assert!(openapi["paths"]["/api/v1/health"]["get"].is_object());
}

#[tokio::test]
async fn answers_are_compressed_for_browsers() {
    let dir = TempDir::new().unwrap();
    let request = Request::builder()
        .uri("/api/openapi.json")
        .header("accept-encoding", "gzip, br")
        .body(Body::empty())
        .unwrap();
    let response = app(state(&dir).await).oneshot(request).await.unwrap();
    assert_eq!(response.headers()["content-encoding"], "gzip");
}

#[tokio::test]
async fn unknown_addresses_are_not_answered_with_the_web_app() {
    let dir = TempDir::new().unwrap();
    let state = state(&dir).await;
    for path in ["/api/v1/unknown", "/_app/immutable/old.js"] {
        assert_eq!(
            send(&state, "GET", path).await.status(),
            StatusCode::NOT_FOUND
        );
    }
    assert_eq!(
        send(&state, "POST", "/weight").await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
}

#[tokio::test]
async fn answers_cannot_be_framed_or_cached() {
    let dir = TempDir::new().unwrap();
    let state = state(&dir).await;
    for path in ["/", "/api/v1/health", "/api/v1/unknown"] {
        let response = send(&state, "GET", path).await;
        let header = |name| response.headers().get(name).map(|v| v.to_str().unwrap());
        assert_eq!(header("x-frame-options"), Some("DENY"), "{path}");
        assert_eq!(header("x-content-type-options"), Some("nosniff"), "{path}");
        let policy = header("content-security-policy").unwrap();
        assert!(policy.contains("frame-ancestors 'none'"), "{path}");
        if path.starts_with("/api/") {
            assert_eq!(header("cache-control"), Some("no-store"), "{path}");
        }
    }
}

fn migrator(migrations: &[(i64, &'static str)]) -> Migrator {
    let migrations = migrations
        .iter()
        .map(|&(version, sql)| {
            Migration::new(
                version,
                Cow::Borrowed("test"),
                MigrationType::Simple,
                sql.into_sql_str(),
                false,
            )
        })
        .collect();
    Migrator::with_migrations(migrations)
}

async fn migrate(pool: &SqlitePool, migrations: &[(i64, &'static str)], backups: &Path) -> usize {
    db::migrate(pool, &migrator(migrations), backups)
        .await
        .unwrap();
    backup::list(backups).unwrap().len()
}

#[tokio::test]
async fn migrations_back_up_existing_data_first() {
    const FIRST: (i64, &str) = (1, "CREATE TABLE a (id INTEGER)");
    const SECOND: (i64, &str) = (2, "CREATE TABLE b (id INTEGER)");
    let dir = TempDir::new().unwrap();
    let AppState {
        pool, backup_dir, ..
    } = state(&dir).await;

    assert_eq!(
        migrate(&pool, &[FIRST], &backup_dir).await,
        0,
        "new database"
    );
    assert_eq!(
        migrate(&pool, &[FIRST], &backup_dir).await,
        0,
        "nothing pending"
    );
    assert_eq!(migrate(&pool, &[FIRST, SECOND], &backup_dir).await, 1);

    let older_version = db::migrate(&pool, &migrator(&[FIRST]), &backup_dir).await;
    assert!(older_version.is_err(), "an older version must not start");

    pool.close().await;
    let database = dir.path().join("papfit.db");
    let backup = &backup::list(&backup_dir).unwrap()[0].path;
    backup::restore(backup, &database).await.unwrap();
    let pool = db::open(&database).await.unwrap();
    db::migrate(&pool, &migrator(&[FIRST]), &backup_dir)
        .await
        .expect("the older version starts after a restore");
}
