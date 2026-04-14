use crate::models;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

#[derive(Clone, Debug)]
pub(crate) struct State {
    pub(crate) db: models::Db,
}

impl State {
    pub(crate) fn new() -> Self {
        Self {
            db: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}
