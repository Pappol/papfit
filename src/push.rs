//! Web push: sending a message to a browser through its maker's push service.

use std::{sync::LazyLock, time::Duration};

use anyhow::{Context, Result, anyhow, bail};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD as BASE64};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;
use utoipa::ToSchema;
use web_push_native::{
    Auth, WebPushBuilder,
    jwt_simple::algorithms::{ECDSAP256PublicKeyLike, ES256KeyPair},
    p256::PublicKey,
};

/// Push services want to know who to contact about problems.
const CONTACT: &str = "https://github.com/Pappol/papfit";
const KEY_SETTING: &str = "push_private_key";

/// The push services of Safari, Chrome, Firefox and Edge.
const SERVICES: [&str; 4] = [
    ".push.apple.com",
    "fcm.googleapis.com",
    ".push.services.mozilla.com",
    ".notify.windows.com",
];

static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("the HTTP client settings are valid")
});

#[derive(Clone, Debug, Deserialize, Serialize, ToSchema, sqlx::FromRow)]
pub struct Device {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
    /// The address Papfit was opened at, such as `https://pi.example.ts.net`.
    pub app_url: String,
}

pub struct Message<'a> {
    pub title: &'a str,
    pub body: &'a str,
    /// The page to open, such as `/`.
    pub page: &'a str,
    /// Dropped if it cannot be delivered within this time.
    pub valid_for: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Delivery {
    Accepted,
    /// The browser no longer wants messages, so the device should be forgotten.
    Gone,
}

impl Device {
    /// Checks that messages can be encrypted for this device and only go to a real push service.
    pub fn validate(&self) -> Result<()> {
        self.keys()?;
        let endpoint = reqwest::Url::parse(&self.endpoint)?;
        let host = endpoint.host_str().unwrap_or_default();
        let known = SERVICES
            .iter()
            .any(|service| match service.strip_prefix('.') {
                Some(_) => host.ends_with(service),
                None => host == *service,
            });
        if endpoint.scheme() != "https" || !known {
            bail!("unknown push service {host}");
        }
        let app_url = reqwest::Url::parse(&self.app_url)?;
        if !matches!(app_url.scheme(), "http" | "https") {
            bail!("invalid app address");
        }
        Ok(())
    }

    fn keys(&self) -> Result<(PublicKey, Auth)> {
        let key = PublicKey::from_sec1_bytes(&BASE64.decode(&self.p256dh)?)
            .map_err(|_| anyhow!("invalid device key"))?;
        let auth = Auth::try_from(BASE64.decode(&self.auth)?)
            .map_err(|_| anyhow!("invalid device secret"))?;
        Ok((key, auth))
    }
}

/// Creates the key that identifies this server, unless there is one already.
///
/// It is kept in the database so that devices still accept messages after a backup is restored.
pub async fn ensure_key(pool: &SqlitePool) -> Result<()> {
    sqlx::query("INSERT INTO setting (key, value) VALUES (?, ?) ON CONFLICT DO NOTHING")
        .bind(KEY_SETTING)
        .bind(BASE64.encode(ES256KeyPair::generate().to_bytes()))
        .execute(pool)
        .await?;
    Ok(())
}

async fn load_key(pool: &SqlitePool) -> Result<ES256KeyPair> {
    let key: String = sqlx::query_scalar("SELECT value FROM setting WHERE key = ?")
        .bind(KEY_SETTING)
        .fetch_one(pool)
        .await?;
    ES256KeyPair::from_bytes(&BASE64.decode(key)?).map_err(|e| anyhow!("invalid push key: {e}"))
}

/// The key a browser needs to subscribe to messages from this server.
pub async fn public_key(pool: &SqlitePool) -> Result<String> {
    let key = load_key(pool).await?;
    let point = key.public_key().public_key().to_bytes_uncompressed();
    Ok(BASE64.encode(point))
}

pub async fn send(pool: &SqlitePool, device: &Device, message: &Message<'_>) -> Result<Delivery> {
    let (device_key, auth) = device.keys()?;
    let server_key = load_key(pool).await?;
    // Safari shows this format by itself. The service worker shows it in other browsers.
    let body = json!({
        "web_push": 8030,
        "notification": {
            "title": message.title,
            "body": message.body,
            "lang": "it",
            "navigate": format!("{}{}", device.app_url.trim_end_matches('/'), message.page),
        }
    });
    let (parts, body) = WebPushBuilder::new(device.endpoint.parse()?, device_key, auth)
        .with_valid_duration(message.valid_for)
        .with_vapid(&server_key, CONTACT)
        .build(body.to_string())
        .context("cannot encrypt the message")?
        .into_parts();

    let response = HTTP
        .post(&device.endpoint)
        .headers(parts.headers)
        .header("urgency", "high")
        .body(body)
        .send()
        .await
        // The address is a secret that lets anyone send messages to this device.
        .map_err(reqwest::Error::without_url)
        .context("cannot reach the push service")?;
    match response.status().as_u16() {
        200..=299 => Ok(Delivery::Accepted),
        404 | 410 => Ok(Delivery::Gone),
        status => {
            let reason = response.text().await.unwrap_or_default();
            bail!("the push service answered {status}: {reason}")
        }
    }
}
