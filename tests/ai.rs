mod common;

use axum::http::StatusCode;
use common::Client;
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde_json::{Value, json};

const OK: StatusCode = StatusCode::OK;
const INVALID: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

fn today() -> Date {
    TimeZone::UTC.to_datetime(Timestamp::now()).date()
}

async fn get(client: &Client, path: &str) -> Value {
    let (status, body) = client.send("GET", path, &[], Value::Null).await;
    assert_eq!(status, OK);
    body
}

async fn post(client: &Client, path: &str, body: &Value) -> StatusCode {
    client.send("POST", path, &[], body.clone()).await.0
}

/// A person of 100 kg who needs 2,650 kcal and has the standard diet.
async fn new_client() -> Client {
    let client = Client::new().await;
    client.start_plan(&today().to_string()).await;
    client
}

fn diet_plan(kcal: i64) -> Value {
    let kinds = [
        "breakfast",
        "morning_snack",
        "lunch",
        "afternoon_snack",
        "dinner",
    ];
    let meals: Vec<_> = kinds
        .iter()
        .map(|kind| {
            let item = json!({ "food": "Pasta", "amount": "80 g", "kcal": kcal / 5 });
            json!({ "meal": kind, "name": "Pasta", "items": [item] })
        })
        .collect();
    json!({ "starts_on": today(), "target_kcal": kcal, "week": vec![meals; 7], "reason": "Prova" })
}

/// `days` equal walks and then rest.
fn training_plan(days: usize, minutes: i64) -> Value {
    let walk = json!({
        "sport": "walking", "name": "Camminata", "minutes": minutes, "steps": ["Con calma."]
    });
    let week: Vec<_> = (0..7)
        .map(|day| {
            if day < days {
                walk.clone()
            } else {
                Value::Null
            }
        })
        .collect();
    json!({ "starts_on": today(), "week": week, "reason": "Prova" })
}

#[tokio::test]
async fn the_review_uses_the_day_of_the_user() {
    let client = new_client().await;
    // At any moment, at least one of these is on another day than UTC.
    for timezone in ["Pacific/Kiritimati", "Etc/GMT+12"] {
        sqlx::query("INSERT OR REPLACE INTO setting VALUES ('timezone', ?)")
            .bind(timezone)
            .execute(&client.state.pool)
            .await
            .unwrap();
        let there = TimeZone::get(timezone).unwrap();
        let day = Timestamp::now().to_zoned_datetime(there).date();
        let context = get(&client, "/ai/context").await;
        assert_eq!(context["today"], json!(day), "{timezone}");
    }
}

/// A plan that is brought back is a new one with the same content.
fn content(mut plan: Value) -> Value {
    plan.as_object_mut().unwrap().remove("id");
    plan
}

fn with(mut plan: Value, pointer: &str, value: Value) -> Value {
    *plan.pointer_mut(pointer).unwrap() = value;
    plan
}

#[tokio::test]
async fn the_context_has_everything_and_reading_it_changes_nothing() {
    let empty = Client::new().await;
    let context = get(&empty, "/ai/context").await;
    assert_eq!(context["diet_limits"], Value::Null);
    assert_eq!(
        post(&empty, "/ai/diet-plan", &diet_plan(2100)).await,
        INVALID
    );

    let client = new_client().await;
    let context = get(&client, "/ai/context?weeks=2").await;
    assert_eq!(context["reports"].as_array().unwrap().len(), 2);
    let days = context["days"].as_array().unwrap();
    assert!((8..=14).contains(&days.len()));
    assert_eq!(days.last().unwrap()["training"]["day"], json!(today()));
    assert_eq!(days.last().unwrap()["meals"].as_array().unwrap().len(), 5);
    let limits = json!({ "min_target_kcal": 1900, "max_target_kcal": 2750 });
    assert_eq!(context["diet_limits"], limits);
    let (status, _) = client
        .send("GET", "/ai/context?weeks=0", &[], Value::Null)
        .await;
    assert_eq!(status, INVALID);
}

#[tokio::test]
async fn a_diet_plan_applies_and_can_be_undone() {
    let client = new_client().await;
    let plan = async || content(get(&client, "/diet/plan").await["plan"].clone());
    let standard = plan().await;
    let undo = json!({ "starts_on": today() });
    assert_eq!(post(&client, "/diet/plan/undo", &undo).await, INVALID);

    let mut new = diet_plan(2000);
    new["dry_run"] = json!(true);
    assert_eq!(post(&client, "/ai/diet-plan", &new).await, OK);
    assert_eq!(plan().await, standard, "a dry run changes nothing");

    for kcal in [2000, 1950] {
        assert_eq!(post(&client, "/ai/diet-plan", &diet_plan(kcal)).await, OK);
        assert_eq!(plan().await["target_kcal"], kcal);
    }
    assert_eq!(plan().await["reason"], "Prova");

    post(&client, "/diet/plan/undo", &undo).await;
    assert_eq!(plan().await["target_kcal"], 2000);
    post(&client, "/diet/plan/undo", &undo).await;
    assert_eq!(plan().await, standard);
    assert_eq!(post(&client, "/diet/plan/undo", &undo).await, INVALID);
}

#[tokio::test]
async fn a_repeated_undo_goes_back_only_once() {
    let client = new_client().await;
    let start = json!({ "starts_on": today(), "level": 1 });
    post(&client, "/training/plan/standard", &start).await;
    for (kind, new) in [
        ("diet", [diet_plan(2000), diet_plan(1950)]),
        ("training", [training_plan(3, 20), training_plan(3, 22)]),
    ] {
        for plan in &new {
            assert_eq!(post(&client, &format!("/ai/{kind}-plan"), plan).await, OK);
        }
        let path = format!("/{kind}/plan");
        let plan = async || get(&client, &path).await["plan"].clone();
        let undone = plan().await;
        let undo = json!({ "starts_on": today(), "plan_id": undone["id"] });
        for _ in 0..2 {
            let status = post(&client, &format!("{path}/undo"), &undo).await;
            assert_eq!(status, StatusCode::NO_CONTENT);
            assert_eq!(plan().await["week"], new[0]["week"]);
        }

        let older = undone["id"].as_i64().unwrap() - 1;
        let undo = json!({ "starts_on": today(), "plan_id": older });
        let status = post(&client, &format!("{path}/undo"), &undo).await;
        assert_eq!(status, INVALID, "another plan has started since");
    }
}

#[tokio::test]
async fn unsafe_diet_plans_are_refused() {
    let client = new_client().await;
    let good = diet_plan(2100);
    let yesterday = json!(today() - 2.days());
    for (name, plan) in [
        ("too little", diet_plan(1800)),
        ("too much", diet_plan(2900)),
        ("in the past", with(good.clone(), "/starts_on", yesterday)),
        ("no reason", with(good.clone(), "/reason", json!(" "))),
        (
            "six days",
            with(
                good.clone(),
                "/week",
                json!(vec![good["week"][0].clone(); 6]),
            ),
        ),
        (
            "a day too light",
            with(good.clone(), "/week/3/2/items/0/kcal", json!(0)),
        ),
        (
            "negative",
            with(good.clone(), "/week/3/2/items/0/kcal", json!(-420)),
        ),
        (
            "two dinners",
            with(good.clone(), "/week/3/2/meal", json!("dinner")),
        ),
        (
            "overflow",
            with(good.clone(), "/week/3/2/items/0/kcal", json!(i64::MAX)),
        ),
    ] {
        assert_eq!(
            post(&client, "/ai/diet-plan", &plan).await,
            INVALID,
            "{name}"
        );
    }
    assert_eq!(post(&client, "/ai/diet-plan", &good).await, OK);
}

#[tokio::test]
async fn losing_weight_too_fast_stops_further_cuts() {
    let client = new_client().await;
    let min = async || get(&client, "/ai/context").await["diet_limits"]["min_target_kcal"].clone();
    // 30 kg in three weeks.
    for days in 0..=21 {
        let day = today() - days.days();
        let kg = 90.0 + 1.5 * f64::from(days);
        client
            .put(&format!("/weight/{day}"), json!({ "kg": kg }))
            .await;
    }
    let target = get(&client, "/diet/plan").await["plan"]["target_kcal"].clone();
    assert_eq!(min().await, target);
}

#[tokio::test]
async fn a_training_plan_applies_and_can_be_undone() {
    let client = Client::new().await;
    let start = json!({ "starts_on": today(), "level": 2 });
    post(&client, "/training/plan/standard", &start).await;
    let plan = async || content(get(&client, "/training/plan").await["plan"].clone());
    let standard = plan().await;

    assert_eq!(
        post(&client, "/ai/training-plan", &training_plan(5, 25)).await,
        OK
    );
    let new = plan().await;
    assert_eq!((&new["level"], &new["can_undo"]), (&json!(2), &json!(true)));
    post(
        &client,
        "/training/plan/undo",
        &json!({ "starts_on": today() }),
    )
    .await;
    assert_eq!(plan().await, standard);
}

#[tokio::test]
async fn training_cannot_grow_too_fast() {
    let client = Client::new().await;
    // At most a quarter more than the 75 minutes of the easiest week.
    for (name, plan) in [
        ("too long", training_plan(4, 25)),
        ("no rest", training_plan(7, 10)),
        ("empty", training_plan(0, 10)),
        (
            "nothing to do",
            with(training_plan(3, 10), "/week/0/steps", json!([])),
        ),
        (
            "negative",
            with(training_plan(4, 25), "/week/0/minutes", json!(-25)),
        ),
        ("one long session", training_plan(1, 91)),
    ] {
        assert_eq!(
            post(&client, "/ai/training-plan", &plan).await,
            INVALID,
            "{name}"
        );
    }
    assert_eq!(
        post(&client, "/ai/training-plan", &training_plan(3, 31)).await,
        OK
    );
    // A second plan on the same day is not compared with the first.
    assert_eq!(
        post(&client, "/ai/training-plan", &training_plan(4, 25)).await,
        INVALID
    );
}
