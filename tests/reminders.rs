mod common;

use std::sync::{Arc, Mutex};

use axum::{Router, body::Bytes, extract::State, http::StatusCode, routing::post};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD as BASE64};
use common::Client;
use jiff::Timestamp;
use papfit::reminders;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use web_push_native::p256::{SecretKey, elliptic_curve::Generate};

type Shared<T> = Arc<Mutex<T>>;

const AUTH: [u8; 16] = [7; 16];

/// Stands in for Apple's push service and for the phone that decrypts the message.
struct Phone {
    key: SecretKey,
    received: Shared<Vec<Bytes>>,
    answer: Shared<StatusCode>,
}

impl Phone {
    /// Registers a phone directly in the database, because the API only accepts real services.
    async fn register(client: &Client) -> Self {
        let phone = Self {
            key: SecretKey::generate(),
            received: Arc::default(),
            answer: Arc::new(Mutex::new(StatusCode::CREATED)),
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/device", listener.local_addr().unwrap());
        let service = Router::new()
            .route(
                "/device",
                post(
                    async |State((received, answer)): State<(
                        Shared<Vec<Bytes>>,
                        Shared<StatusCode>,
                    )>,
                           body: Bytes| {
                        received.lock().unwrap().push(body);
                        *answer.lock().unwrap()
                    },
                ),
            )
            .with_state((phone.received.clone(), phone.answer.clone()));
        tokio::spawn(async move { axum::serve(listener, service).await });

        let pool = &client.state.pool;
        sqlx::query("INSERT INTO push_device VALUES (?, ?, ?, 'https://papfit.example/')")
            .bind(endpoint)
            .bind(BASE64.encode(phone.key.public_key().to_sec1_bytes()))
            .bind(BASE64.encode(AUTH))
            .execute(pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO setting VALUES ('timezone', 'Europe/Rome')")
            .execute(pool)
            .await
            .unwrap();
        phone
    }

    fn answer_with(&self, status: StatusCode) {
        *self.answer.lock().unwrap() = status;
    }

    fn take_messages(&self) -> Vec<Value> {
        let received = std::mem::take(&mut *self.received.lock().unwrap());
        received
            .into_iter()
            .map(|body| {
                let text = web_push_native::decrypt(body.to_vec(), &self.key, &AUTH).unwrap();
                serde_json::from_slice(&text).unwrap()
            })
            .collect()
    }
}

/// Sends what is due at a time in Italy, and returns the number of messages.
async fn sent_at(client: &Client, phone: &Phone, local_time: &str) -> usize {
    let now: Timestamp = local_time.parse().unwrap();
    reminders::send_due(&client.state.pool, now).await.unwrap();
    phone.take_messages().len()
}

// In January 2026, the 5th is a Monday. Italy is one hour ahead of UTC.
const MONDAY_0730: &str = "2026-01-05T07:30:00+01:00";

#[tokio::test]
async fn the_message_opens_the_app_and_has_no_numbers() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    reminders::send_due(&client.state.pool, MONDAY_0730.parse().unwrap())
        .await
        .unwrap();

    let messages = phone.take_messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["web_push"], 8030);
    let notification = &messages[0]["notification"];
    assert_eq!(notification["navigate"], "https://papfit.example/weight");
    let text = format!("{}{}", notification["title"], notification["body"]);
    assert!(!text.contains(|c: char| c.is_ascii_digit()), "{text}");
}

#[tokio::test]
async fn a_reminder_is_sent_once_on_its_days() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    for (time, expected) in [
        ("2026-01-05T07:29:00+01:00", 0),
        (MONDAY_0730, 1),
        ("2026-01-05T07:31:00+01:00", 0),
        ("2026-01-06T07:30:00+01:00", 0),
        ("2026-01-07T08:29:00+01:00", 1),
        ("2026-01-09T08:30:00+01:00", 0),
        // In summer, Italy is two hours ahead.
        ("2026-07-06T07:30:00+02:00", 1),
    ] {
        assert_eq!(sent_at(&client, &phone, time).await, expected, "{time}");
    }
}

#[tokio::test]
async fn a_reminder_about_a_day_opens_that_day() {
    let client = Client::new().await;
    client.start_plan("2026-01-05").await;
    let phone = Phone::register(&client).await;
    for (time, page) in [
        ("2026-01-05T09:00:00+01:00", "/day/sleep?day=2026-01-05"),
        ("2026-01-05T21:00:00+01:00", "/day/food?day=2026-01-05"),
    ] {
        reminders::send_due(&client.state.pool, time.parse().unwrap())
            .await
            .unwrap();
        let messages = phone.take_messages();
        assert_eq!(messages.len(), 1, "{time}");
        let address = format!("https://papfit.example{page}");
        assert_eq!(messages[0]["notification"]["navigate"], address);
    }
}

#[tokio::test]
async fn no_reminder_after_weighing_in() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    client.put("/weight/2026-01-05", json!({ "kg": 80 })).await;
    assert_eq!(sent_at(&client, &phone, MONDAY_0730).await, 0);
}

#[tokio::test]
async fn meals_are_reminded_of_only_while_some_are_missing() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    let monday = "2026-01-05T21:00:00+01:00";
    assert_eq!(sent_at(&client, &phone, monday).await, 0, "no plan yet");

    client.start_plan("2026-01-01").await;
    assert_eq!(sent_at(&client, &phone, monday).await, 1);

    let meals = [
        "breakfast",
        "morning_snack",
        "lunch",
        "afternoon_snack",
        "dinner",
    ];
    for meal in meals {
        let path = format!("/diet/days/2026-01-06/meals/{meal}");
        client.put(&path, json!({ "status": "skipped" })).await;
    }
    let tuesday = "2026-01-06T21:00:00+01:00";
    assert_eq!(sent_at(&client, &phone, tuesday).await, 0);
}

#[tokio::test]
async fn sleep_is_reminded_of_until_it_is_entered() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    let monday = "2026-01-05T09:00:00+01:00";
    assert_eq!(sent_at(&client, &phone, monday).await, 1);

    let night = json!({ "minutes": 420, "quality": 4 });
    client.put("/sleep/nights/2026-01-06", night).await;
    let tuesday = "2026-01-06T09:00:00+01:00";
    assert_eq!(sent_at(&client, &phone, tuesday).await, 0);
}

#[tokio::test]
async fn the_report_comes_on_sunday() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    for (time, expected) in [
        ("2026-01-10T19:00:00+01:00", 0),
        ("2026-01-11T19:00:00+01:00", 1),
        ("2026-01-11T19:01:00+01:00", 0),
    ] {
        assert_eq!(sent_at(&client, &phone, time).await, expected, "{time}");
    }
}

#[tokio::test]
async fn a_failed_reminder_is_tried_again() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    phone.answer_with(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(sent_at(&client, &phone, MONDAY_0730).await, 1);
    phone.answer_with(StatusCode::CREATED);
    assert_eq!(
        sent_at(&client, &phone, "2026-01-05T07:31:00+01:00").await,
        1
    );
    assert_eq!(
        sent_at(&client, &phone, "2026-01-05T07:32:00+01:00").await,
        0
    );
}

#[tokio::test]
async fn an_expired_device_is_removed() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    phone.answer_with(StatusCode::GONE);
    assert_eq!(sent_at(&client, &phone, MONDAY_0730).await, 1);
    assert_eq!(
        sent_at(&client, &phone, "2026-01-05T07:31:00+01:00").await,
        0
    );
}

#[tokio::test]
async fn the_schedule_can_be_changed() {
    let client = Client::new().await;
    let phone = Phone::register(&client).await;
    let path = "/notifications/reminders/weigh_in";
    for invalid in [
        json!({ "enabled": true, "time": "25:00", "weekdays": [1] }),
        json!({ "enabled": true, "time": "07:00", "weekdays": [8] }),
        json!({ "enabled": true, "time": "07:00", "weekdays": [] }),
    ] {
        let (status, _) = client.put(path, invalid).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let schedule = json!({ "enabled": true, "time": "21:15", "weekdays": [7, 1, 1] });
    let (status, _) = client.put(path, schedule).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, body) = client.send("GET", "/notifications", &[], Value::Null).await;
    assert_eq!(
        body["reminders"][3],
        json!({ "kind": "weigh_in", "enabled": true, "time": "21:15", "weekdays": [1, 7] })
    );
    assert_eq!(sent_at(&client, &phone, MONDAY_0730).await, 0);
    assert_eq!(
        sent_at(&client, &phone, "2026-01-05T21:15:00+01:00").await,
        1
    );

    let off = json!({ "enabled": false, "time": "21:15", "weekdays": [1, 7] });
    client.put(path, off).await;
    assert_eq!(
        sent_at(&client, &phone, "2026-01-11T21:15:00+01:00").await,
        0
    );
}

#[tokio::test]
async fn only_real_push_services_are_accepted() {
    let client = Client::new().await;
    let key = BASE64.encode(SecretKey::generate().public_key().to_sec1_bytes());
    let device = |endpoint: &str, timezone: &str| {
        json!({
            "endpoint": endpoint,
            "p256dh": key,
            "auth": BASE64.encode(AUTH),
            "app_url": "https://papfit.example",
            "timezone": timezone,
        })
    };
    for (endpoint, timezone, expected) in [
        (
            "https://web.push.apple.com/abc",
            "Europe/Rome",
            StatusCode::NO_CONTENT,
        ),
        (
            "https://web.push.apple.com/abc",
            "Europe/Nowhere",
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "http://web.push.apple.com/abc",
            "Europe/Rome",
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "https://192.168.1.1/abc",
            "Europe/Rome",
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "https://push.apple.com.evil.example/",
            "Europe/Rome",
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let (status, _) = client
            .put("/notifications/device", device(endpoint, timezone))
            .await;
        assert_eq!(status, expected, "{endpoint} {timezone}");
    }
}
