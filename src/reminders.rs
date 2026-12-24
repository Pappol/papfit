//! Reminders, when to send them, and the devices that receive them.

use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time},
    tz::TimeZone,
};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState, diet,
    error::{ApiError, ErrorBody},
    push::{self, Delivery, Device, Message},
    settings,
};

const TIMEZONE_SETTING: &str = "timezone";
const TIME_FORMAT: &str = "%H:%M";
/// After this long a missed reminder is skipped, for example when the Pi was off.
const LATE_LIMIT: SignedDuration = SignedDuration::from_hours(1);
/// Shorter than the 10 seconds the web app waits, so that it can show what went wrong.
const TEST_LIMIT: Duration = Duration::from_secs(8);

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_notifications))
        .routes(routes!(put_device, delete_device))
        .routes(routes!(send_test))
        .routes(routes!(put_reminder))
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
enum Kind {
    LogMeals,
    LogSleep,
    WeeklyReport,
    WeighIn,
}

impl Kind {
    /// Pages about one day name it, because the user may only tap the reminder after midnight.
    fn message(self, day: Date) -> Message {
        // The text shows on the lock screen, so it must not contain any numbers.
        match self {
            Self::LogMeals => Message {
                title: "Segna i tuoi pasti",
                body: "Spunta quello che hai mangiato oggi e aggiungi gli extra.",
                page: format!("/day/food?day={day}"),
                valid_for: Duration::from_secs(3 * 60 * 60),
            },
            Self::LogSleep => Message {
                title: "Com'è andata la notte?",
                body: "Segna quanto e come hai dormito.",
                page: format!("/day/sleep?day={day}"),
                valid_for: Duration::from_secs(4 * 60 * 60),
            },
            Self::WeeklyReport => Message {
                title: "Il tuo report settimanale",
                body: "Guarda com'è andata la settimana.",
                page: "/report".into(),
                valid_for: Duration::from_secs(24 * 60 * 60),
            },
            Self::WeighIn => Message {
                title: "È ora di pesarsi",
                body: "Sali sulla bilancia e inserisci il tuo peso.",
                page: "/weight".into(),
                valid_for: Duration::from_secs(4 * 60 * 60),
            },
        }
    }

    /// Whether the user already did what the reminder is about.
    async fn is_done(self, pool: &SqlitePool, day: Date) -> Result<bool, sqlx::Error> {
        match self {
            Self::LogMeals => Ok(diet::load_day(pool, day).await?.is_logged()),
            Self::LogSleep => {
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sleep WHERE day = ?)")
                    .bind(day.to_string())
                    .fetch_one(pool)
                    .await
            }
            Self::WeeklyReport => Ok(false),
            Self::WeighIn => {
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM weigh_in WHERE day = ?)")
                    .bind(day.to_string())
                    .fetch_one(pool)
                    .await
            }
        }
    }
}

#[derive(sqlx::FromRow)]
struct ReminderRow {
    kind: Kind,
    enabled: bool,
    time: String,
    #[sqlx(json)]
    weekdays: Vec<i8>,
    last_sent_on: Option<String>,
}

async fn load_reminders(pool: &SqlitePool) -> Result<Vec<ReminderRow>, sqlx::Error> {
    sqlx::query_as("SELECT kind, enabled, time, weekdays, last_sent_on FROM reminder ORDER BY kind")
        .fetch_all(pool)
        .await
}

/// Today where the user is, as far as known. Without a time zone it is the day in UTC.
pub async fn load_today(pool: &SqlitePool) -> Result<Date> {
    let timezone = match settings::load(pool, TIMEZONE_SETTING).await? {
        Some(timezone) => TimeZone::get(&timezone)?,
        None => TimeZone::UTC,
    };
    Ok(Timestamp::now().to_zoned_datetime(timezone).date())
}

/// Checks every minute whether a reminder is due.
pub async fn run(pool: SqlitePool) {
    let mut timer = tokio::time::interval(Duration::from_secs(60));
    loop {
        timer.tick().await;
        if let Err(error) = send_due(&pool, Timestamp::now()).await {
            tracing::error!("cannot send reminders: {error:#}");
        }
    }
}

pub async fn send_due(pool: &SqlitePool, now: Timestamp) -> Result<()> {
    // The first device to turn on notifications sets the time zone.
    let Some(timezone) = settings::load(pool, TIMEZONE_SETTING).await? else {
        return Ok(());
    };
    let has_device: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM push_device)")
        .fetch_one(pool)
        .await?;
    if !has_device {
        return Ok(());
    }
    let now = now.to_zoned_datetime(TimeZone::get(&timezone)?);
    let today = now.date().to_string();

    for reminder in load_reminders(pool).await? {
        let due_at = Time::strptime(TIME_FORMAT, &reminder.time)?;
        let late_by = due_at.duration_until(now.time());
        let due = reminder.enabled
            && reminder
                .weekdays
                .contains(&now.weekday().to_monday_one_offset())
            && late_by >= SignedDuration::ZERO
            && late_by < LATE_LIMIT
            && reminder.last_sent_on.as_ref() != Some(&today);
        if !due || reminder.kind.is_done(pool, now.date()).await? {
            continue;
        }
        // Stored first. If the card is full or broken, no reminder is better than one every minute.
        set_last_sent(pool, reminder.kind, Some(&today)).await?;
        let sent = send_to_all(pool, &reminder.kind.message(now.date())).await;
        if !matches!(sent, Ok(true)) {
            // Without any success it is tried again in a minute.
            set_last_sent(pool, reminder.kind, reminder.last_sent_on.as_deref()).await?;
        }
        sent?;
    }
    Ok(())
}

async fn set_last_sent(
    pool: &SqlitePool,
    kind: Kind,
    day: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE reminder SET last_sent_on = ? WHERE kind = ?")
        .bind(day)
        .bind(kind)
        .execute(pool)
        .await?;
    Ok(())
}

/// Returns whether at least one device got the message.
async fn send_to_all(pool: &SqlitePool, message: &Message) -> Result<bool> {
    let devices: Vec<Device> =
        sqlx::query_as("SELECT endpoint, p256dh, auth, app_url FROM push_device")
            .fetch_all(pool)
            .await?;
    let mut sent = false;
    for device in devices {
        match push::send(pool, &device, message).await {
            Ok(Delivery::Accepted) => sent = true,
            Ok(Delivery::Gone) => {
                tracing::warn!("a device no longer accepts notifications, removing it");
                remove_device(pool, &device.endpoint).await?;
            }
            Err(error) => tracing::error!("cannot send a notification: {error:#}"),
        }
    }
    Ok(sent)
}

async fn remove_device(pool: &SqlitePool, endpoint: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM push_device WHERE endpoint = ?")
        .bind(endpoint)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Deserialize, Serialize, ToSchema)]
struct Schedule {
    enabled: bool,
    /// Local time, such as `07:30`.
    time: String,
    /// Monday is 1 and Sunday is 7.
    weekdays: Vec<i8>,
}

#[derive(Serialize, ToSchema)]
struct Reminder {
    kind: Kind,
    #[serde(flatten)]
    schedule: Schedule,
}

#[derive(Serialize, ToSchema)]
struct Notifications {
    /// The key a browser needs to subscribe.
    public_key: String,
    reminders: Vec<Reminder>,
}

/// Get the reminders, and the key that a browser needs to receive them.
#[utoipa::path(get, path = "/notifications", responses((status = 200, body = Notifications)))]
async fn get_notifications(State(state): State<AppState>) -> Result<Json<Notifications>, ApiError> {
    let public_key = push::public_key(&state.pool).await?;
    let reminders = load_reminders(&state.pool)
        .await?
        .into_iter()
        .map(|r| Reminder {
            kind: r.kind,
            schedule: Schedule {
                enabled: r.enabled,
                time: r.time,
                weekdays: r.weekdays,
            },
        })
        .collect();
    Ok(Json(Notifications {
        public_key,
        reminders,
    }))
}

#[derive(Deserialize, ToSchema)]
struct NewDevice {
    #[serde(flatten)]
    device: Device,
    /// The time zone reminders follow from now on, such as `Europe/Rome`.
    timezone: String,
}

/// Send notifications to a browser. Safe to repeat.
#[utoipa::path(
    put,
    path = "/notifications/device",
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_device(
    State(state): State<AppState>,
    Json(NewDevice { device, timezone }): Json<NewDevice>,
) -> Result<StatusCode, ApiError> {
    if let Err(error) = device.validate() {
        return Err(ApiError::Invalid(format!(
            "Le notifiche di questo browser non sono supportate. Dettagli tecnici: {error}."
        )));
    }
    if TimeZone::get(&timezone).is_err() {
        return Err(ApiError::Invalid(format!(
            "Fuso orario sconosciuto: {timezone}."
        )));
    }
    let mut transaction = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO push_device (endpoint, p256dh, auth, app_url) VALUES (?, ?, ?, ?) \
         ON CONFLICT (endpoint) DO UPDATE SET \
         p256dh = excluded.p256dh, auth = excluded.auth, app_url = excluded.app_url",
    )
    .bind(device.endpoint)
    .bind(device.p256dh)
    .bind(device.auth)
    .bind(device.app_url)
    .execute(&mut *transaction)
    .await?;
    settings::save(&mut *transaction, TIMEZONE_SETTING, &timezone).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
struct DeviceId {
    endpoint: String,
}

/// Stop sending notifications to a browser.
#[utoipa::path(delete, path = "/notifications/device", responses((status = 204)))]
async fn delete_device(
    State(state): State<AppState>,
    Json(DeviceId { endpoint }): Json<DeviceId>,
) -> Result<StatusCode, ApiError> {
    remove_device(&state.pool, &endpoint).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Send a test notification to one browser.
#[utoipa::path(
    post,
    path = "/notifications/test",
    responses(
        (status = 204),
        (status = 422, body = ErrorBody),
        (status = 502, body = ErrorBody, description = "The push service refused the message")
    )
)]
async fn send_test(
    State(state): State<AppState>,
    Json(DeviceId { endpoint }): Json<DeviceId>,
) -> Result<StatusCode, ApiError> {
    let turned_off = || ApiError::Invalid("Disattiva e riattiva le notifiche.".into());
    let device: Device = sqlx::query_as(
        "SELECT endpoint, p256dh, auth, app_url FROM push_device WHERE endpoint = ?",
    )
    .bind(&endpoint)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(turned_off)?;
    let message = Message {
        title: "Le notifiche di Papfit funzionano",
        body: "Questa è una prova.",
        page: "/notifications".into(),
        valid_for: Duration::from_secs(5 * 60),
    };
    let sent = tokio::time::timeout(TEST_LIMIT, push::send(&state.pool, &device, &message))
        .await
        .unwrap_or_else(|_| Err(anyhow!("the push service did not answer in time")));
    match sent {
        Ok(Delivery::Accepted) => Ok(StatusCode::NO_CONTENT),
        Ok(Delivery::Gone) => {
            remove_device(&state.pool, &endpoint).await?;
            Err(turned_off())
        }
        Err(error) => Err(ApiError::Push(error)),
    }
}

/// Change when a reminder is sent.
#[utoipa::path(
    put,
    path = "/notifications/reminders/{kind}",
    params(("kind" = Kind, Path)),
    responses((status = 204), (status = 422, body = ErrorBody))
)]
async fn put_reminder(
    State(state): State<AppState>,
    Path(kind): Path<Kind>,
    Json(mut schedule): Json<Schedule>,
) -> Result<StatusCode, ApiError> {
    let time = Time::strptime(TIME_FORMAT, &schedule.time)
        .map_err(|_| ApiError::Invalid("Inserisci l'orario in ore e minuti.".into()))?;
    schedule.weekdays.sort_unstable();
    schedule.weekdays.dedup();
    if schedule.weekdays.iter().any(|day| !(1..=7).contains(day)) {
        return Err(ApiError::Invalid(
            "I giorni della settimana vanno da 1 a 7.".into(),
        ));
    }
    if schedule.enabled && schedule.weekdays.is_empty() {
        return Err(ApiError::Invalid("Scegli almeno un giorno.".into()));
    }
    let weekdays = serde_json::to_string(&schedule.weekdays).context("cannot store weekdays")?;
    // A new time later today should still be used, even if a reminder was already sent.
    sqlx::query(
        "UPDATE reminder SET enabled = ?, time = ?, weekdays = ?, last_sent_on = NULL WHERE kind = ?",
    )
    .bind(schedule.enabled)
    .bind(time.strftime(TIME_FORMAT).to_string())
    .bind(weekdays)
    .bind(kind)
    .execute(&state.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
