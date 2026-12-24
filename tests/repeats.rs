mod common;

use axum::http::StatusCode;
use common::Client;
use serde_json::{Value, json};

#[tokio::test]
async fn a_repeated_request_adds_something_only_once() {
    let client = Client::new().await;
    let extra = json!({ "name": "Gelato", "kcal": 250 });
    let session = json!({ "sport": "cycling", "minutes": 30 });
    for (add, day, list, body) in [
        (
            "/diet/days/2026-01-05/extras",
            "/diet/days/2026-01-05",
            "extras",
            extra,
        ),
        (
            "/training/days/2026-01-05/sessions",
            "/training/days/2026-01-05",
            "sessions",
            session,
        ),
    ] {
        let count = async || {
            let (_, day) = client.send("GET", day, &[], Value::Null).await;
            day[list].as_array().unwrap().len()
        };
        for (key, expected) in [("a", 1), ("a", 1), ("b", 2)] {
            let headers = [("idempotency-key", key)];
            let (status, _) = client.send("POST", add, &headers, body.clone()).await;
            assert_eq!(status, StatusCode::NO_CONTENT);
            assert_eq!(count().await, expected, "{add} {key}");
        }
        // Without a key, the same thing twice is two things.
        for expected in [3, 4] {
            client.send("POST", add, &[], body.clone()).await;
            assert_eq!(count().await, expected, "{add}");
        }
        let headers = [("idempotency-key", &*"a".repeat(65))];
        let (status, _) = client.send("POST", add, &headers, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}
