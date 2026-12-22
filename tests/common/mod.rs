use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use papfit::{AppState, app, db, push};
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;

pub struct Client {
    pub state: AppState,
    _dir: TempDir,
}

impl Client {
    pub async fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let backup_dir = dir.path().join("backups");
        let pool = db::open(&dir.path().join("papfit.db")).await.unwrap();
        db::migrate(&pool, &db::MIGRATOR, &backup_dir)
            .await
            .unwrap();
        push::ensure_key(&pool).await.unwrap();
        Self {
            state: AppState { pool, backup_dir },
            _dir: dir,
        }
    }

    pub async fn send(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Value,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(format!("/api/v1{path}"))
            .header("content-type", "application/json");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = app(self.state.clone()).oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    pub async fn put(&self, path: &str, body: Value) -> (StatusCode, Value) {
        self.send("PUT", path, &[], body).await
    }
}
