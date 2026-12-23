mod common;

use axum::http::StatusCode;
use common::Client;
use jiff::{Timestamp, ToSpan, tz::TimeZone};
use serde_json::{Value, json};

// A Monday, which has a walk at every level.
const MONDAY: &str = "2026-01-05";

async fn get(client: &Client, path: &str) -> Value {
    let (status, body) = client.send("GET", path, &[], Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    body
}

async fn start(client: &Client, day: &str, level: usize) -> StatusCode {
    let plan = json!({ "starts_on": day, "level": level });
    client
        .send("POST", "/training/plan/standard", &[], plan)
        .await
        .0
}

async fn log(client: &Client, day: &str, body: Value) -> StatusCode {
    client
        .put(&format!("/training/days/{day}/planned"), body)
        .await
        .0
}

#[tokio::test]
async fn a_workout_counts_only_once_it_is_logged() {
    let client = Client::new().await;
    client
        .put(&format!("/weight/{MONDAY}"), json!({ "kg": 80 }))
        .await;
    assert_eq!(start(&client, MONDAY, 1).await, StatusCode::NO_CONTENT);

    let path = format!("/training/days/{MONDAY}");
    let planned = get(&client, &path).await["planned"].clone();
    assert_eq!(planned["status"], Value::Null);
    assert_eq!(
        (&planned["minutes"], &planned["done_minutes"]),
        (&json!(20), &json!(0))
    );

    log(&client, MONDAY, json!({ "status": "done" })).await;
    let done = get(&client, &path).await["planned"].clone();
    assert_eq!(
        (&done["done_minutes"], &done["kcal"]),
        (&json!(20), &json!(67))
    );

    log(&client, MONDAY, json!({ "status": "done", "minutes": 30 })).await;
    let longer = get(&client, &path).await["planned"].clone();
    assert_eq!(
        (&longer["minutes"], &longer["done_minutes"]),
        (&json!(20), &json!(30))
    );

    log(&client, MONDAY, json!({ "status": "skipped" })).await;
    let skipped = get(&client, &path).await["planned"].clone();
    assert_eq!(
        (&skipped["done_minutes"], &skipped["kcal"]),
        (&json!(0), &Value::Null)
    );

    client
        .send("DELETE", &format!("{path}/planned"), &[], Value::Null)
        .await;
    assert_eq!(get(&client, &path).await["planned"], planned);
}

#[tokio::test]
async fn a_new_plan_does_not_change_the_past() {
    let client = Client::new().await;
    start(&client, MONDAY, 1).await;
    log(&client, "2026-01-12", json!({ "status": "done" })).await;
    start(&client, "2026-01-12", 4).await;
    for (day, minutes) in [(MONDAY, 20), ("2026-01-12", 20), ("2026-01-19", 35)] {
        let planned = get(&client, &format!("/training/days/{day}")).await["planned"].clone();
        assert_eq!(planned["minutes"], minutes, "{day}");
    }
}

#[tokio::test]
async fn other_activities_can_be_added_and_removed() {
    let client = Client::new().await;
    let path = format!("/training/days/{MONDAY}");
    let sessions = format!("{path}/sessions");
    let swim = json!({ "sport": "swimming", "minutes": 40 });
    assert_eq!(
        client.send("POST", &sessions, &[], swim).await.0,
        StatusCode::NO_CONTENT
    );
    let day = get(&client, &path).await;
    assert_eq!(day["sessions"][0]["minutes"], 40);
    assert_eq!(day["sessions"][0]["kcal"], Value::Null, "no weight yet");

    let session = format!("/training/sessions/{}", day["sessions"][0]["id"]);
    client.send("DELETE", &session, &[], Value::Null).await;
    assert_eq!(get(&client, &path).await["sessions"], json!([]));
}

#[tokio::test]
async fn implausible_entries_are_refused() {
    let client = Client::new().await;
    let invalid = StatusCode::UNPROCESSABLE_ENTITY;
    assert_eq!(start(&client, MONDAY, 0).await, invalid);
    assert_eq!(start(&client, MONDAY, 5).await, invalid);
    assert_eq!(start(&client, "2999-01-01", 1).await, invalid);
    start(&client, MONDAY, 1).await;
    for (day, body) in [
        // A rest day.
        ("2026-01-06", json!({ "status": "done" })),
        ("2999-01-01", json!({ "status": "done" })),
        (MONDAY, json!({ "status": "done", "minutes": 0 })),
        (MONDAY, json!({ "status": "done", "minutes": 601 })),
    ] {
        assert_eq!(
            log(&client, day, body.clone()).await,
            invalid,
            "{day} {body}"
        );
    }
}

#[tokio::test]
async fn the_next_level_is_suggested_after_two_good_weeks() {
    let client = Client::new().await;
    let today = TimeZone::UTC.to_datetime(Timestamp::now()).date();
    start(&client, &(today - 14.days()).to_string(), 1).await;
    let suggestion = async || get(&client, "/training/plan").await["suggested_level"].clone();
    assert_eq!(suggestion().await, Value::Null);
    for days in 1..=14 {
        let day = (today - days.days()).to_string();
        log(&client, &day, json!({ "status": "done" })).await;
    }
    assert_eq!(suggestion().await, 2);
    start(&client, &today.to_string(), 2).await;
    assert_eq!(suggestion().await, Value::Null);
}

#[tokio::test]
async fn the_report_sums_up_the_week_so_far() {
    let client = Client::new().await;
    client.start_plan("2026-01-01").await;
    start(&client, "2026-01-01", 1).await;
    client.put("/weight/2026-01-06", json!({ "kg": 90 })).await;
    for meal in [
        "breakfast",
        "morning_snack",
        "lunch",
        "afternoon_snack",
        "dinner",
    ] {
        let path = format!("/diet/days/{MONDAY}/meals/{meal}");
        client.put(&path, json!({ "status": "eaten" })).await;
    }
    // An unfinished day must not lower the average.
    let breakfast = "/diet/days/2026-01-06/meals/breakfast";
    client.put(breakfast, json!({ "status": "skipped" })).await;
    log(&client, MONDAY, json!({ "status": "done" })).await;
    let ride = json!({ "sport": "cycling", "minutes": 15 });
    client
        .send("POST", "/training/days/2026-01-06/sessions", &[], ride)
        .await;

    let report = get(&client, "/report/2026-01-07").await;
    assert_eq!(
        (&report["from"], &report["to"]),
        (&json!(MONDAY), &json!("2026-01-07"))
    );
    let diet = &report["diet"];
    assert_eq!(
        (&diet["planned_meals"], &diet["eaten_meals"]),
        (&json!(15), &json!(5))
    );
    assert_eq!(
        (&diet["skipped_meals"], &diet["complete_days"]),
        (&json!(1), &json!(1))
    );
    assert!((2000..2200).contains(&diet["average_kcal"].as_i64().unwrap()));
    let training = &report["training"];
    assert_eq!(
        (&training["planned"], &training["done"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(training["minutes"], 35);
    // Five days at 10% each close 41% of the 10 kg gap.
    let weight = &report["weight"];
    assert!((weight["change_kg"].as_f64().unwrap() + 4.0951).abs() < 1e-6);
    assert_eq!(weight["milestones"].as_array().unwrap().len(), 2);

    assert_eq!(
        get(&client, "/report/2025-12-31").await["weight"],
        Value::Null
    );
}
