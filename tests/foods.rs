mod common;

use axum::http::StatusCode;
use common::Client;
use serde_json::{Value, json};

async fn search(client: &Client, query: &str) -> Vec<Value> {
    let path = format!("/foods?q={query}");
    let (status, body) = client.send("GET", &path, &[], Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{query}: {body}");
    body.as_array().unwrap().clone()
}

#[tokio::test]
async fn finds_products_and_generic_foods() {
    let client = Client::new().await;
    let nutella = json!({
        "name": "Nutella", "brand": "Ferrero", "kcal_per_100": 539, "unit": "g"
    });
    for query in ["nutella", "NUTEL", "nutella%20ferrero", "ferrero%20nutella"] {
        assert_eq!(search(&client, query).await[0], nutella, "{query}");
    }
    let apple = &search(&client, "mele").await[0];
    assert_eq!(apple["name"], "Mela, cruda");
    assert_eq!(apple["brand"], Value::Null);
    assert_eq!(search(&client, "cocacola%20zero").await[0]["unit"], "ml");
}

#[tokio::test]
async fn answers_with_a_short_list() {
    let client = Client::new().await;
    assert_eq!(search(&client, "cioccolato").await.len(), 20);
    for query in ["", "a", "%20-%20", "qwertyuiop", "%25"] {
        assert!(search(&client, query).await.is_empty(), "{query}");
    }
}
