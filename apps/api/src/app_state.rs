use crate::infra::turso::pool::DatabasePool;
use std::sync::Arc;

use crate::features::{list::infra::services::ListServices, task::infra::services::TaskServices};

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) lists: Arc<ListServices>,
    pub(crate) tasks: Arc<TaskServices>,
}

impl AppState {
    pub(crate) fn new(pool: DatabasePool) -> Self {
        Self {
            lists: Arc::new(ListServices::new(pool.clone())),
            tasks: Arc::new(TaskServices::new(pool)),
        }
    }
}
