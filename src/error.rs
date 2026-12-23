use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

pub enum ApiError {
    /// The request makes no sense. The message is shown to the user.
    Invalid(String),
    /// A push service did not accept a notification.
    Push(anyhow::Error),
    Internal(anyhow::Error),
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    error: String,
}

impl<E: Into<anyhow::Error>> From<E> for ApiError {
    fn from(error: E) -> Self {
        Self::Internal(error.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::Invalid(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            Self::Push(error) => {
                tracing::error!("cannot send a notification: {error:#}");
                (
                    StatusCode::BAD_GATEWAY,
                    format!("Notifica non inviata. Dettagli tecnici: {error:#}."),
                )
            }
            Self::Internal(error) => {
                tracing::error!("request failed: {error:#}");
                let message = "Si è verificato un errore sul server.".into();
                (StatusCode::INTERNAL_SERVER_ERROR, message)
            }
        };
        (status, Json(ErrorBody { error })).into_response()
    }
}
