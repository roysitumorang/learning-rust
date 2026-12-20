use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::borrow::Cow;

use serde_json::json;

// One error type for the whole API, like a custom error struct in Go
// that your middleware turns into an HTTP status.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    BadRequest(&'static str), // fixed messages need no allocation
    #[error("email already exists")]
    Conflict,
    #[error(transparent)]
    Database(#[from] sqlx::Error), // lets `?` convert sqlx errors
}

// Axum calls this to turn our error into an HTTP response.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Conflict => StatusCode::CONFLICT,
            AppError::Database(e) => {
                tracing::error!(error = %e, "database error");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        // Cow: borrow the fixed messages, allocate only if we must format one.
        let message: Cow<'static, str> = match self {
            AppError::NotFound => "not found".into(),
            AppError::BadRequest(msg) => msg.into(),
            AppError::Conflict => "email already exists".into(),
            AppError::Database(_) => "internal error".into(), // don't leak details
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
