use crate::models::Thread;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

pub(crate) struct State {
    pub(crate) db: Arc<RwLock<HashMap<u32, Thread>>>,
}

impl State {
    pub(crate) fn new() -> Self {
        Self {
            db: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}
