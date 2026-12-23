mod common;

use axum::http::StatusCode;
use common::Client;
use jiff::{Timestamp, tz::TimeZone};
use serde_json::{Value, json};

async fn get(client: &Client, path: &str) -> Value {
    let (status, body) = client.send("GET", path, &[], Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    body
}

async fn log(client: &Client, day: &str, minutes: i64, quality: i64) -> StatusCode {
    let night = json!({ "minutes": minutes, "quality": quality });
    client.put(&format!("/sleep/nights/{day}"), night).await.0
}

#[tokio::test]
async fn a_day_has_one_night_which_can_be_corrected_and_removed() {
    let client = Client::new().await;
    for (day, minutes) in [
        ("2026-01-02", 400),
        ("2026-01-01", 450),
        ("2026-01-02", 380),
    ] {
        assert_eq!(log(&client, day, minutes, 4).await, StatusCode::NO_CONTENT);
    }
    let nights = json!([
        { "day": "2026-01-01", "minutes": 450, "quality": 4 },
        { "day": "2026-01-02", "minutes": 380, "quality": 4 },
    ]);
    assert_eq!(get(&client, "/sleep").await["nights"], nights);

    client
        .send("DELETE", "/sleep/nights/2026-01-02", &[], Value::Null)
        .await;
    assert_eq!(
        get(&client, "/sleep").await["nights"],
        json!([nights[0].clone()])
    );
}

#[tokio::test]
async fn nights_and_the_minimum_must_be_plausible() {
    let client = Client::new().await;
    for (day, minutes, quality) in [
        ("2026-01-01", -1, 3),
        ("2026-01-01", 1081, 3),
        ("2026-01-01", 420, 0),
        ("2026-01-01", 420, 6),
        ("2999-01-01", 420, 3),
    ] {
        assert_eq!(
            log(&client, day, minutes, quality).await,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{day} {minutes} {quality}"
        );
    }
    let sleep = get(&client, "/sleep").await;
    assert_eq!(sleep, json!({ "nights": [], "min_minutes": 420 }));

    for (minutes, expected) in [
        (299, StatusCode::UNPROCESSABLE_ENTITY),
        (721, StatusCode::UNPROCESSABLE_ENTITY),
        (450, StatusCode::NO_CONTENT),
    ] {
        let minimum = json!({ "minutes": minutes });
        assert_eq!(client.put("/sleep/minimum", minimum).await.0, expected);
    }
    assert_eq!(get(&client, "/sleep").await["min_minutes"], 450);
}

#[tokio::test]
async fn the_report_sums_up_the_nights_of_the_week() {
    let client = Client::new().await;
    // The 4th is the Sunday before, and the 8th comes after the report.
    for (day, minutes, quality) in [
        ("2026-01-04", 60, 1),
        ("2026-01-05", 420, 4),
        ("2026-01-07", 361, 3),
        ("2026-01-08", 60, 1),
    ] {
        log(&client, day, minutes, quality).await;
    }
    assert_eq!(
        get(&client, "/report/2026-01-07").await["sleep"],
        json!({
            "nights": 2, "average_minutes": 391, "average_quality": 3.5,
            "min_minutes": 420, "enough_nights": 1
        })
    );
    assert_eq!(
        get(&client, "/report/2025-12-31").await["sleep"],
        Value::Null
    );
}

#[tokio::test]
async fn the_review_data_has_each_night() {
    let client = Client::new().await;
    let today = TimeZone::UTC.to_datetime(Timestamp::now()).date();
    log(&client, &today.to_string(), 420, 5).await;
    let context = get(&client, "/ai/context?weeks=2").await;
    let days = context["days"].as_array().unwrap();
    assert_eq!(days.last().unwrap()["sleep"]["minutes"], 420);
    assert_eq!(days[0]["sleep"], Value::Null);
}
