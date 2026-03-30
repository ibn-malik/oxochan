use std::{collections::HashMap, sync::Arc};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::RwLock;

pub(crate) type Db = Arc<RwLock<HashMap<u32, Thread>>>;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[allow(dead_code)]
pub(crate) struct Thread {
    pub(crate) id: u32,
    pub(crate) name: String,
    pub(crate) email: String,
    pub(crate) subject: String,
    pub(crate) comment: String,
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

pub(crate) type Result<T> = core::result::Result<T, Error>;
