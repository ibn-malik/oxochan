use crate::models::AppError;
use axum::{Json, http::StatusCode, response};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Response {
    error: String,
}

impl Response {
    fn new(error: String) -> Self {
        Self { error }
    }
}

impl response::IntoResponse for AppError {
    fn into_response(self) -> response::Response {
        let (status, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not found"),
            AppError::BadRequest(_) => (StatusCode::BAD_REQUEST, "Bad request"),
            AppError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        (status, Json(Response::new(message.to_owned()))).into_response()
    }
}
