mod common;

use axum::http::StatusCode;
use common::Client;
use serde_json::{Value, json};

// A Monday.
const DAY: &str = "2026-01-05";

async fn get(client: &Client, path: &str) -> Value {
    let (status, body) = client.send("GET", path, &[], Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    body
}

async fn day(client: &Client, day: &str) -> Value {
    get(client, &format!("/diet/days/{day}")).await
}

async fn log(client: &Client, day: &str, meal: &str, status: &str) -> StatusCode {
    let path = format!("/diet/days/{day}/meals/{meal}");
    client.put(&path, json!({ "status": status })).await.0
}

#[tokio::test]
async fn a_plan_needs_weight_goal_and_details() {
    let client = Client::new().await;
    let start = json!({ "starts_on": DAY });
    let (status, _) = client.send("POST", "/diet/plan/standard", &[], start).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        get(&client, "/diet/plan").await,
        json!({ "body": null, "needs": null, "plan": null })
    );

    client.start_plan(DAY).await;
    let plan = get(&client, "/diet/plan").await;
    assert_eq!(plan["plan"]["target_kcal"], plan["needs"]["target_kcal"]);
    assert_eq!(plan["plan"]["week"].as_array().unwrap().len(), 7);
}

#[tokio::test]
async fn details_must_be_of_an_adult() {
    let client = Client::new().await;
    for (birth_year, expected) in [
        (1986, StatusCode::NO_CONTENT),
        (2020, StatusCode::UNPROCESSABLE_ENTITY),
        (1886, StatusCode::UNPROCESSABLE_ENTITY),
        (-32768, StatusCode::UNPROCESSABLE_ENTITY),
        (32767, StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        let body = json!({ "sex": "female", "birth_year": birth_year, "activity": "low" });
        assert_eq!(client.put("/body", body).await.0, expected, "{birth_year}");
    }
}

#[tokio::test]
async fn only_logged_meals_and_extras_count() {
    let client = Client::new().await;
    client.start_plan(DAY).await;
    let planned = day(&client, DAY).await;
    assert_eq!(planned["eaten_kcal"], 0);
    assert_eq!(planned["meals"].as_array().unwrap().len(), 5);
    assert_eq!(planned["meals"][0]["status"], Value::Null);
    let breakfast = planned["meals"][0]["kcal"].as_i64().unwrap();

    log(&client, DAY, "breakfast", "eaten").await;
    log(&client, DAY, "lunch", "skipped").await;
    let extras = format!("/diet/days/{DAY}/extras");
    for extra in [
        json!({ "kcal": 300 }),
        json!({ "name": " Gelato ", "kcal": 200 }),
    ] {
        let (status, _) = client.send("POST", &extras, &[], extra).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let logged = day(&client, DAY).await;
    assert_eq!(logged["eaten_kcal"], breakfast + 500);
    assert_eq!(logged["meals"][2]["status"], "skipped");
    assert_eq!(logged["extras"][0]["name"], Value::Null);
    assert_eq!(logged["extras"][1]["name"], "Gelato");

    let extra = format!("/diet/extras/{}", logged["extras"][0]["id"]);
    client.send("DELETE", &extra, &[], Value::Null).await;
    let breakfast_log = format!("/diet/days/{DAY}/meals/breakfast");
    client
        .send("DELETE", &breakfast_log, &[], Value::Null)
        .await;
    assert_eq!(day(&client, DAY).await["eaten_kcal"], 200);
}

#[tokio::test]
async fn a_new_plan_does_not_change_the_past() {
    let client = Client::new().await;
    client.start_plan(DAY).await;
    log(&client, "2026-01-12", "breakfast", "eaten").await;
    let before = day(&client, DAY).await;
    let logged_breakfast = day(&client, "2026-01-12").await["meals"][0].clone();

    // Much lighter, so that every portion changes.
    client.put("/weight/2026-01-12", json!({ "kg": 70 })).await;
    let start = json!({ "starts_on": "2026-01-12" });
    client.send("POST", "/diet/plan/standard", &[], start).await;

    assert_eq!(day(&client, DAY).await, before);
    let after = day(&client, "2026-01-12").await;
    assert_ne!(after["target_kcal"], before["target_kcal"]);
    assert_eq!(after["meals"][0], logged_breakfast);
    assert_ne!(after["meals"][2], before["meals"][2]);
}

#[tokio::test]
async fn implausible_entries_are_refused() {
    let client = Client::new().await;
    client.start_plan(DAY).await;
    let invalid = StatusCode::UNPROCESSABLE_ENTITY;
    assert_eq!(log(&client, "2999-01-01", "lunch", "eaten").await, invalid);
    assert_eq!(log(&client, "2026-01-04", "lunch", "eaten").await, invalid);
    for (day, extra) in [
        (DAY, json!({ "kcal": 0 })),
        (DAY, json!({ "kcal": 50000 })),
        (DAY, json!({ "kcal": 100, "name": "a".repeat(101) })),
        ("2999-01-01", json!({ "kcal": 100 })),
    ] {
        let path = format!("/diet/days/{day}/extras");
        assert_eq!(client.send("POST", &path, &[], extra).await.0, invalid);
    }
}
