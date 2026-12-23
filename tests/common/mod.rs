use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use papfit::{AppState, Example, app, db, push};
use serde_json::{Value, json};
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
            state: AppState {
                pool,
                backup_dir,
                example: Example::default(),
            },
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

    /// Enters made-up details and starts the standard diet.
    #[allow(dead_code, reason = "not every test file uses it")]
    pub async fn start_plan(&self, day: &str) {
        let goal = json!({ "height_cm": 180, "target_kg": 80 });
        let body = json!({ "sex": "male", "birth_year": 1986, "activity": "light" });
        for (path, value) in [
            (format!("/weight/{day}").as_str(), json!({ "kg": 100 })),
            ("/goal", goal),
            ("/body", body),
        ] {
            assert_eq!(self.put(path, value).await.0, StatusCode::NO_CONTENT);
        }
        let start = json!({ "starts_on": day });
        let (status, _) = self.send("POST", "/diet/plan/standard", &[], start).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
}
