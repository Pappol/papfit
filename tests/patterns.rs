mod common;

use axum::http::StatusCode;
use common::Client;
use jiff::{ToSpan, civil::date};
use serde_json::{Value, json};

const MEALS: [&str; 5] = [
    "breakfast",
    "morning_snack",
    "lunch",
    "afternoon_snack",
    "dinner",
];

async fn patterns(client: &Client, today: &str) -> Value {
    let path = format!("/patterns/{today}");
    let (status, body) = client.send("GET", &path, &[], Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

async fn put(client: &Client, path: &str, body: Value) {
    let (status, body) = client.put(path, body).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{path}: {body}");
}

async fn post(client: &Client, path: &str, body: Value) {
    let (status, body) = client.send("POST", path, &[], body).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{path}: {body}");
}

#[tokio::test]
async fn without_data_nothing_is_compared() {
    let client = Client::new().await;
    let answer = patterns(&client, "2026-01-31").await;
    assert_eq!(answer["min_days"], 8);
    assert_eq!(answer["min_sleep_minutes"], 420);
    let patterns = answer["patterns"].as_array().unwrap();
    assert_eq!(patterns.len(), 5);
    for pattern in patterns {
        assert_eq!(pattern["answer"], "too_few_days");
        assert_eq!(pattern["with"], json!({ "days": 0, "average": null }));
    }
}

/// Every other night is short, and an extra follows it. Workouts are planned, but none is logged.
#[tokio::test]
async fn only_what_was_logged_counts() {
    let client = Client::new().await;
    let monday = date(2026, 1, 5);
    client.start_plan(&monday.to_string()).await;
    let start = json!({ "starts_on": monday, "level": 1 });
    post(&client, "/training/plan/standard", start).await;

    for n in 0..28 {
        let day = monday + n.days();
        let short = n % 2 == 0;
        let night = json!({ "minutes": if short { 419 } else { 420 }, "quality": 3 });
        put(&client, &format!("/sleep/nights/{day}"), night).await;
        for meal in MEALS {
            // On the first two days dinner is unknown, so their extras must not count either.
            if n >= 2 || meal != "dinner" {
                let path = format!("/diet/days/{day}/meals/{meal}");
                put(&client, &path, json!({ "status": "eaten" })).await;
            }
        }
        if short {
            let extra = json!({ "name": "Gelato", "kcal": 250 });
            post(&client, &format!("/diet/days/{day}/extras"), extra).await;
        }
    }
    let answer = patterns(&client, "2026-02-01").await;
    // The 1st of February, the last of the 28 days, is not over.
    assert_eq!(
        answer["patterns"][0],
        json!({
            "question": "short_night_extras", "answer": "different",
            "with": { "days": 13, "average": 250.0 }, "without": { "days": 12, "average": 0.0 }
        })
    );
    let workouts = &answer["patterns"][1];
    assert_eq!(workouts["question"], "short_night_workouts");
    assert_eq!(workouts["with"]["days"], 0);
    assert_eq!(workouts["without"]["days"], 0);
    // A planned workout that was not logged is unknown, and a rest day has none.
    let active = &answer["patterns"][2];
    assert_eq!(active["with"]["days"], 0);
    let rest_days = active["without"]["days"].as_u64().unwrap();
    assert!((1..27).contains(&rest_days), "{active}");

    // Three months later these days are too old.
    let later = patterns(&client, "2026-05-01").await;
    assert_eq!(later["patterns"][0]["with"]["days"], 0);
}
