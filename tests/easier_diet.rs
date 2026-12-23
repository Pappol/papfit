mod common;

use axum::http::StatusCode;
use common::Client;
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde_json::{Value, json};

const MEALS: [&str; 5] = [
    "breakfast",
    "morning_snack",
    "lunch",
    "afternoon_snack",
    "dinner",
];
const INVALID: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

fn today() -> Date {
    TimeZone::UTC.to_datetime(Timestamp::now()).date()
}

async fn get(client: &Client, path: &str) -> Value {
    let (status, body) = client.send("GET", path, &[], Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{path}: {body}");
    body
}

async fn alternatives(client: &Client, day: Date, meal: &str) -> Vec<Value> {
    let path = format!("/diet/days/{day}/meals/{meal}/alternatives");
    get(client, &path).await.as_array().unwrap().clone()
}

async fn swap(client: &Client, day: Date, meal: &str, name: &Value) -> StatusCode {
    let path = format!("/diet/days/{day}/meals/{meal}/swap");
    client.put(&path, json!({ "name": name })).await.0
}

fn kcal(dish: &Value) -> i64 {
    let items = dish["items"].as_array().unwrap();
    items.iter().map(|i| i["kcal"].as_i64().unwrap()).sum()
}

#[tokio::test]
async fn every_meal_has_alternatives_with_similar_calories() {
    let client = Client::new().await;
    for kg in [82, 100, 150] {
        client.start_plan(&today().to_string()).await;
        let path = format!("/weight/{}", today());
        client.put(&path, json!({ "kg": kg })).await;
        let start = json!({ "starts_on": today() });
        client.send("POST", "/diet/plan/standard", &[], start).await;
        for day in today().series(1.day()).take(7) {
            let planned = get(&client, &format!("/diet/days/{day}")).await;
            for (index, meal) in MEALS.into_iter().enumerate() {
                let target = planned["meals"][index]["kcal"].as_i64().unwrap();
                let dishes = alternatives(&client, day, meal).await;
                assert!(dishes.len() >= 2, "{kg} kg, {day}, {meal}: {dishes:?}");
                for dish in dishes {
                    let margin = (target / 20).max(25);
                    assert!((kcal(&dish) - target).abs() <= margin, "{target}: {dish}");
                    assert_eq!(dish["meal"], meal);
                    let menu = planned["meals"].as_array().unwrap();
                    assert!(menu.iter().all(|m| m["name"] != dish["name"]));
                }
            }
        }
    }
}

#[tokio::test]
async fn a_swap_changes_one_day_and_can_be_undone() {
    let client = Client::new().await;
    client.start_plan(&today().to_string()).await;
    let path = format!("/diet/days/{}", today());
    let before = get(&client, &path).await;
    let next_week = format!("/diet/days/{}", today() + 7.days());
    let dish = alternatives(&client, today(), "dinner").await[0].clone();

    assert_eq!(
        swap(&client, today(), "dinner", &dish["name"]).await,
        StatusCode::NO_CONTENT
    );
    let swapped = get(&client, &path).await;
    assert_eq!(swapped["meals"][4]["name"], dish["name"]);
    assert_eq!(swapped["meals"][4]["items"], dish["items"]);
    assert_eq!(swapped["meals"][4]["status"], Value::Null);
    assert_eq!(
        swapped["meals"][4]["swapped_from"],
        before["meals"][4]["name"]
    );
    assert_eq!(swapped["eaten_kcal"], 0);
    let other = get(&client, &next_week).await;
    assert_eq!(other["meals"], before["meals"]);
    let week = get(&client, &format!("{path}/week")).await;
    assert_eq!(week.as_array().unwrap().len(), 7);
    assert_eq!(week[0], swapped);

    // What counts is the dish that was eaten.
    let log = format!("{path}/meals/dinner");
    client.put(&log, json!({ "status": "eaten" })).await;
    assert_eq!(get(&client, &path).await["eaten_kcal"], kcal(&dish));
    let context = get(&client, "/ai/context?weeks=1").await;
    let logged = context["days"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        logged["meals"][4]["swapped_from"],
        before["meals"][4]["name"]
    );

    let undo = format!("{log}/swap");
    let refused = client.send("DELETE", &undo, &[], Value::Null).await.0;
    assert_eq!(refused, INVALID);
    client.send("DELETE", &log, &[], Value::Null).await;
    client.send("DELETE", &undo, &[], Value::Null).await;
    assert_eq!(get(&client, &path).await, before);
}

#[tokio::test]
async fn a_new_plan_ends_the_swaps() {
    let client = Client::new().await;
    client.start_plan(&today().to_string()).await;
    let path = format!("/diet/days/{}", today());
    let before = get(&client, &path).await;
    let dish = alternatives(&client, today(), "lunch").await[0]["name"].clone();
    swap(&client, today(), "lunch", &dish).await;
    let start = json!({ "starts_on": today() });
    client.send("POST", "/diet/plan/standard", &[], start).await;
    assert_eq!(get(&client, &path).await, before);
}

#[tokio::test]
async fn impossible_swaps_are_refused() {
    let client = Client::new().await;
    client.start_plan(&today().to_string()).await;
    let dish = alternatives(&client, today(), "lunch").await[0]["name"].clone();
    let unknown = json!("Lasagne");
    assert_eq!(swap(&client, today(), "lunch", &unknown).await, INVALID);
    assert_eq!(swap(&client, today(), "breakfast", &dish).await, INVALID);
    for day in [today() - 1.day(), today() + 30.days()] {
        assert_eq!(swap(&client, day, "lunch", &dish).await, INVALID);
    }
    let log = format!("/diet/days/{}/meals/lunch", today());
    client.put(&log, json!({ "status": "skipped" })).await;
    assert_eq!(swap(&client, today(), "lunch", &dish).await, INVALID);
}

async fn item(client: &Client, food: &str) -> Value {
    let shopping = get(client, "/diet/shopping").await;
    let items = shopping["list"]["items"].as_array().unwrap();
    let found = items.iter().find(|i| i["food"] == food);
    found.unwrap_or_else(|| panic!("no {food}")).clone()
}

#[tokio::test]
async fn the_shopping_list_adds_up_the_plan() {
    let client = Client::new().await;
    let start = json!({ "starts_on": today(), "days": 7 });
    let empty = json!({ "has_plan": false, "list": null });
    assert_eq!(get(&client, "/diet/shopping").await, empty);
    let refused = client.put("/diet/shopping", start.clone()).await.0;
    assert_eq!(refused, INVALID);

    client.start_plan(&today().to_string()).await;
    let (status, _) = client.put("/diet/shopping", start.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let list = get(&client, "/diet/shopping").await["list"].clone();
    assert_eq!(list["ends_on"], (today() + 6.days()).to_string());
    // 200 g on five mornings, 10 g on twelve occasions, and two eggs once.
    assert_eq!(
        item(&client, "Latte parzialmente scremato").await["amount"],
        "1 kg"
    );
    assert_eq!(item(&client, "Olio d'oliva").await["amount"], "120 g");
    assert_eq!(item(&client, "Uova").await["amount"], "2");

    // Ticks stay while the days go by, and end with a new list.
    let bought = json!({ "food": "Uova", "bought": true });
    client.put("/diet/shopping/bought", bought.clone()).await;
    assert_eq!(item(&client, "Uova").await["bought"], true);
    let log = format!("/diet/days/{}/meals/breakfast", today());
    client.put(&log, json!({ "status": "eaten" })).await;
    assert_eq!(item(&client, "Uova").await["bought"], true);
    let back = json!({ "food": "Uova", "bought": false });
    client.put("/diet/shopping/bought", back).await;
    assert_eq!(item(&client, "Uova").await["bought"], false);
    client.put("/diet/shopping/bought", bought).await;
    client.put("/diet/shopping", start).await;
    assert_eq!(item(&client, "Uova").await["bought"], false);

    for (starts_on, days) in [
        (today(), 0),
        (today(), 8),
        (today() - 3.days(), 7),
        (today() + 20.days(), 7),
        (Date::MAX, 7),
    ] {
        let list = json!({ "starts_on": starts_on, "days": days });
        assert_eq!(client.put("/diet/shopping", list).await.0, INVALID);
    }
    let unknown = json!({ "food": "Lasagne", "bought": true });
    let refused = client.put("/diet/shopping/bought", unknown).await.0;
    assert_eq!(refused, INVALID);
}

#[tokio::test]
async fn a_swap_that_needs_more_ends_the_tick() {
    let client = Client::new().await;
    client.start_plan(&today().to_string()).await;
    let start = json!({ "starts_on": today(), "days": 7 });
    client.put("/diet/shopping", start).await;
    for food in ["Uova", "Olio d'oliva"] {
        let bought = json!({ "food": food, "bought": true });
        client.put("/diet/shopping/bought", bought).await;
    }
    for day in today().series(1.day()).take(7) {
        let eggs = json!("Uova al pomodoro con pane");
        swap(&client, day, "dinner", &eggs).await;
    }
    let eggs = item(&client, "Uova").await;
    assert_ne!(eggs["amount"], "2");
    assert_eq!(eggs["bought"], false);
}

#[tokio::test]
async fn quick_extras_start_with_common_ones() {
    let client = Client::new().await;
    let extras = get(&client, "/diet/quick-extras").await;
    assert_eq!(extras[0], json!({ "name": "Gelato", "kcal": 250 }));
    let path = format!("/diet/days/{}/extras", today());
    for _ in 0..2 {
        let extra = json!({ "name": "Tiramisù", "kcal": 400 });
        client.send("POST", &path, &[], extra).await;
    }
    let extras = get(&client, "/diet/quick-extras").await;
    assert_eq!(extras[0], json!({ "name": "Tiramisù", "kcal": 400 }));
}
