use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use papfit::{AppState, app, db};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

struct Client {
    state: AppState,
    _dir: TempDir,
}

impl Client {
    async fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let backup_dir = dir.path().join("backups");
        let pool = db::open(&dir.path().join("papfit.db")).await.unwrap();
        db::migrate(&pool, &db::MIGRATOR, &backup_dir)
            .await
            .unwrap();
        Self {
            state: AppState { pool, backup_dir },
            _dir: dir,
        }
    }

    async fn send(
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

    async fn put(&self, path: &str, body: Value) -> (StatusCode, Value) {
        self.send("PUT", path, &[], body).await
    }

    async fn weight(&self) -> Value {
        self.send("GET", "/weight", &[], Value::Null).await.1
    }
}

#[tokio::test]
async fn a_day_has_one_weight_which_can_be_corrected_and_removed() {
    let client = Client::new().await;
    for (day, kg) in [
        ("2026-01-02", 99.0),
        ("2026-01-01", 100.0),
        ("2026-01-02", 90.0),
    ] {
        let (status, _) = client
            .put(&format!("/weight/{day}"), json!({ "kg": kg }))
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    assert_eq!(
        client.weight().await["weigh_ins"],
        json!([
            { "day": "2026-01-01", "kg": 100.0, "trend_kg": 100.0 },
            { "day": "2026-01-02", "kg": 90.0, "trend_kg": 99.0 },
        ])
    );

    let (status, _) = client
        .send("DELETE", "/weight/2026-01-02", &[], Value::Null)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        client.weight().await["weigh_ins"].as_array().unwrap().len(),
        1
    );
}

#[tokio::test]
async fn weights_must_be_plausible() {
    let client = Client::new().await;
    for (path, kg) in [
        ("/weight/2026-01-01", 7.0),
        ("/weight/2026-01-01", 1000.0),
        ("/weight/2999-01-01", 80.0),
    ] {
        let (status, body) = client.put(path, json!({ "kg": kg })).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body["error"].is_string());
    }
    let (status, _) = client.put("/weight/yesterday", json!({ "kg": 80 })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(client.weight().await["weigh_ins"], json!([]));
}

#[tokio::test]
async fn an_underweight_goal_is_refused() {
    let client = Client::new().await;
    let (status, body) = client
        .put("/goal", json!({ "height_cm": 200, "target_kg": 73.9 }))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["error"],
        "The lowest healthy weight for this height is 74.0 kg."
    );

    let goal = json!({ "height_cm": 200.0, "target_kg": 74.0 });
    let (status, _) = client.put("/goal", goal.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(client.weight().await["goal"], goal);
}

#[tokio::test]
async fn other_websites_cannot_change_anything() {
    let client = Client::new().await;
    let host = ("host", "papfit.example");
    let cases: [(&[(&str, &str)], bool); 6] = [
        (&[("sec-fetch-site", "same-origin")], true),
        (&[("sec-fetch-site", "cross-site")], false),
        (&[("sec-fetch-site", "same-site")], false),
        (&[host, ("origin", "https://papfit.example")], true),
        (&[host, ("origin", "https://evil.example")], false),
        (&[host, ("origin", "null")], false),
    ];
    for (headers, allowed) in cases {
        let (status, _) = client
            .send("PUT", "/weight/2026-01-01", headers, json!({ "kg": 80 }))
            .await;
        let expected = if allowed {
            StatusCode::NO_CONTENT
        } else {
            StatusCode::FORBIDDEN
        };
        assert_eq!(status, expected, "{headers:?}");
    }
}
