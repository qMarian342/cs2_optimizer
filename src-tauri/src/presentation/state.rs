use cs2opt_core::infrastructure::runtime::SessionWatcher;
use cs2opt_core::OptimizerService;
use std::sync::Arc;

pub struct AppState {
    /// `Err` when initialisation failed (e.g. backup.json location not writable).
    pub service: Result<Arc<OptimizerService>, String>,
    pub watcher: SessionWatcher,
}

impl AppState {
    pub fn svc(&self) -> Result<Arc<OptimizerService>, String> {
        self.service.clone()
    }
}
