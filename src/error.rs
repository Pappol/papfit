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
    Database(sqlx::Error),
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    error: String,
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::Invalid(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            Self::Database(error) => {
                tracing::error!("database error: {error}");
                let message = "Papfit could not use its database.".into();
                (StatusCode::INTERNAL_SERVER_ERROR, message)
            }
        };
        (status, Json(ErrorBody { error })).into_response()
    }
}
