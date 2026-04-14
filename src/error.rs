use axum::{Json, http::StatusCode, response};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum Error {
    #[error("could not parse config: {0}")]
    Config(#[from] config::ConfigError),

    #[error("could not connect to database: {0}")]
    Startup(#[source] sqlx::Error),

    #[error("could not execute database statement: {0}")]
    Db(#[source] sqlx::Error),

    #[error("could not serve app: {0}")]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    App(#[from] AppError),
}

#[derive(Clone, Debug, Error, Deserialize, Serialize)]
pub(crate) enum AppError {
    #[error("resource not found")]
    NotFound,

    #[error("bad request: {0}")]
    BadRequest(String),

    #[error("internal server error")]
    Internal,
}

pub(crate) type Result<T> = core::result::Result<T, Error>;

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
