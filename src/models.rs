use std::{collections::HashMap, sync::Arc};

use axum::{http, response};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::RwLock;

pub(crate) type Db = Arc<RwLock<HashMap<u32, Thread>>>;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[allow(dead_code)]
pub(crate) struct Thread {
    name: String,
    email: String,
    subject: String,
    comment: String,
}

#[derive(Debug, Error)]
pub(crate) enum Error {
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

impl response::IntoResponse for AppError {
    fn into_response(self) -> response::Response {
        let status = match self {
            AppError::NotFound => http::StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => http::StatusCode::BAD_REQUEST,
            AppError::Internal => http::StatusCode::INTERNAL_SERVER_ERROR,
        };

        (
            status,
            format!("Something went wrong: {}", self.to_string()),
        )
            .into_response()
    }
}

pub(crate) type Result<T> = core::result::Result<T, Error>;
