mod common;

use std::time::Duration;

use axum::http::StatusCode;
use common::Client;
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde_json::{Value, json};

fn today() -> Date {
    TimeZone::UTC.to_datetime(Timestamp::now()).date()
}

async fn get(client: &Client, path: &str) -> Value {
    let (status, body) = client.send("GET", path, &[], Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{path}: {body}");
    body
}

async fn start(client: &Client) {
    let body = json!({ "today": today() });
    let (status, body) = client.send("POST", "/example", &[], body).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
}

async fn stop(client: &Client) {
    let (status, _) = client.send("DELETE", "/example", &[], Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn the_example_covers_every_part_of_the_app() {
    let client = Client::new().await;
    start(&client).await;

    let weight = get(&client, "/weight").await;
    assert!(weight["weigh_ins"].as_array().unwrap().len() > 30);
    assert!(weight["goal_forecast"].is_string());
    let milestones = weight["milestones"].as_array().unwrap();
    assert!(milestones.iter().any(|m| m["reached_on"].is_string()));
    assert!(milestones.iter().any(|m| m["reached_on"].is_null()));

    let diet = get(&client, "/diet/plan").await;
    assert!(diet["plan"]["reason"].is_string());
    assert_eq!(diet["plan"]["can_undo"], true);

    let training = get(&client, "/training/plan").await;
    assert_eq!(training["plan"]["level"], 3);
    assert_eq!(training["suggested_level"], 4);

    let last_week = today() - 7.days();
    let context = get(&client, "/ai/context?weeks=12").await;
    let days = context["days"].as_array().unwrap();
    let has = |test: &dyn Fn(&Value) -> bool| days.iter().any(test);
    assert!(has(&|d| !d["extras"].as_array().unwrap().is_empty()));
    assert!(has(&|d| !d["training"]["sessions"]
        .as_array()
        .unwrap()
        .is_empty()));
    assert!(has(&|d| d["training"]["planned"]["status"] == "skipped"));
    assert!(has(&|d| d["meals"][4]["status"] == "skipped"));
    assert!(has(&|d| d["meals"][4]["swapped_from"].is_string()));
    let shopping = get(&client, "/diet/shopping").await;
    let items = shopping["list"]["items"].as_array().unwrap();
    assert!(items.iter().any(|i| i["bought"] == true));
    assert!(items.iter().any(|i| i["bought"] == false));
    let report = get(&client, &format!("/report/{last_week}")).await;
    assert!(report["weight"].is_object() && report["sleep"].is_object());

    let patterns = get(&client, &format!("/patterns/{}", today())).await;
    let answers: Vec<_> = patterns["patterns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["answer"].as_str().unwrap())
        .collect();
    assert_eq!(answers[0], "different", "{patterns}");
    assert!(answers.contains(&"unclear"), "{patterns}");

    // Left open, so that the user can try to enter something.
    let day = get(&client, &format!("/diet/days/{}", today())).await;
    assert_eq!(day["meals"][0]["status"], "eaten");
    assert_eq!(day["meals"][4]["status"], Value::Null);
}

#[tokio::test]
async fn own_data_is_untouched_by_the_example() {
    let client = Client::new().await;
    let path = format!("/weight/{}", today());
    client.put(&path, json!({ "kg": 70 })).await;
    let own = get(&client, "/weight").await;

    start(&client).await;
    assert_ne!(get(&client, "/weight").await, own);
    let (status, _) = client.put(&path, json!({ "kg": 85 })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    client
        .put("/sleep/minimum", json!({ "minutes": 480 }))
        .await;
    stop(&client).await;

    assert_eq!(get(&client, "/weight").await, own);
    let sleep = get(&client, "/sleep").await;
    assert_eq!(sleep, json!({ "nights": [], "min_minutes": 420 }));
}

#[tokio::test]
async fn a_change_meant_for_the_other_data_is_refused() {
    let client = Client::new().await;
    let path = format!("/weight/{}", today());
    let put = async |source: &str| {
        let headers = [("papfit-data", source)];
        let body = json!({ "kg": 85 });
        client.send("PUT", &path, &headers, body).await.0
    };
    assert_eq!(put("example").await, StatusCode::CONFLICT);
    assert_eq!(put("own").await, StatusCode::NO_CONTENT);
    start(&client).await;
    assert_eq!(put("own").await, StatusCode::CONFLICT);
    assert_eq!(put("example").await, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn reminders_always_use_the_own_database() {
    let client = Client::new().await;
    let own = get(&client, "/notifications").await;
    start(&client).await;
    assert_eq!(get(&client, "/notifications").await, own);

    let off = json!({ "enabled": false, "time": "08:00", "weekdays": [1] });
    client.put("/notifications/reminders/weigh_in", off).await;
    stop(&client).await;
    assert_ne!(get(&client, "/notifications").await, own);
}

#[tokio::test]
async fn a_cancelled_request_keeps_the_example_data() {
    let client = Client::new().await;
    start(&client).await;

    // The server drops a request when its page is closed, at whatever point it has reached.
    let path = format!("/report/{}", today());
    for micros in (0..10_000).step_by(100) {
        let request = client.send("GET", &path, &[], Value::Null);
        let _ = tokio::time::timeout(Duration::from_micros(micros), request).await;
    }
    get(&client, "/weight").await;
}
