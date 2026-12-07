use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use deviceforge_application::ApplicationService;
use deviceforge_operations::FlashPlan;

use crate::jobs::{DeviceLocks, JobManager};

pub struct AppState {
    pub service: Arc<ApplicationService>,
    pub jobs: Arc<JobManager>,
    pub locks: Arc<DeviceLocks>,
    pub pending_flash: Mutex<HashMap<String, PendingFlash>>,
    pub pending_erase: Mutex<HashMap<String, PendingErase>>,
    next_token: AtomicU64,
}

impl AppState {
    #[must_use]
    pub fn new(service: Arc<ApplicationService>) -> Self {
        Self {
            service,
            jobs: Arc::new(JobManager::new()),
            locks: Arc::new(DeviceLocks::new()),
            pending_flash: Mutex::new(HashMap::new()),
            pending_erase: Mutex::new(HashMap::new()),
            next_token: AtomicU64::new(1),
        }
    }

    pub fn next_token(&self) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let counter = self.next_token.fetch_add(1, Ordering::Relaxed);
        format!("{now:032x}{counter:016x}")
    }
}

pub struct PendingFlash {
    pub plan: FlashPlan,
    pub serial: Option<String>,
    pub device_id: String,
    pub device_label: String,
    pub created: Instant,
}

pub struct PendingErase {
    pub serial: Option<String>,
    pub partition: String,
    pub device_id: String,
    pub device_label: String,
    pub created: Instant,
}
