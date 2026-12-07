use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use deviceforge_application::ApplicationService;
use deviceforge_core::{LogLevel, Progress, Reporter};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobView {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub device: String,
    pub status: JobStatus,
    pub progress: Option<f64>,
    pub phase: Option<String>,
    pub message: Option<String>,
    pub logs: Vec<String>,
    pub error: Option<String>,
    pub result: Option<Value>,
    pub created_at: u64,
    pub started_at: Option<u64>,
    pub finished_at: Option<u64>,
    pub cancellable: bool,
}

struct JobRecord {
    view: JobView,
    cancel: Arc<AtomicBool>,
}

pub struct JobManager {
    jobs: Mutex<Vec<JobRecord>>,
    next: AtomicU64,
}

impl JobManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            jobs: Mutex::new(Vec::new()),
            next: AtomicU64::new(1),
        }
    }

    fn create(
        &self,
        kind: &str,
        title: &str,
        device: &str,
        cancellable: bool,
    ) -> (String, Arc<AtomicBool>) {
        let id = format!("job-{}", self.next.fetch_add(1, Ordering::Relaxed));
        let cancel = Arc::new(AtomicBool::new(false));
        let view = JobView {
            id: id.clone(),
            kind: kind.to_string(),
            title: title.to_string(),
            device: device.to_string(),
            status: JobStatus::Queued,
            progress: None,
            phase: None,
            message: None,
            logs: Vec::new(),
            error: None,
            result: None,
            created_at: unix_now(),
            started_at: None,
            finished_at: None,
            cancellable,
        };
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.push(JobRecord {
                view,
                cancel: cancel.clone(),
            });
        }
        (id, cancel)
    }

    fn update<F>(&self, id: &str, update: F) -> Option<JobView>
    where
        F: FnOnce(&mut JobView),
    {
        let mut jobs = self.jobs.lock().ok()?;
        let record = jobs.iter_mut().find(|job| job.view.id == id)?;
        update(&mut record.view);
        Some(record.view.clone())
    }

    fn finish(
        &self,
        id: &str,
        status: JobStatus,
        result: Option<Value>,
        error: Option<String>,
    ) -> Option<JobView> {
        self.update(id, |view| {
            view.status = status;
            view.finished_at = Some(unix_now());
            view.result = result;
            view.error = error;
            if status == JobStatus::Succeeded {
                view.progress = Some(100.0);
                view.phase = Some("completed".into());
            }
        })
    }

    fn push_log(&self, id: &str, message: String) -> Option<JobView> {
        self.update(id, |view| {
            if view.logs.len() >= 300 {
                view.logs.remove(0);
            }
            view.logs.push(message.clone());
            view.message = Some(message);
        })
    }

    fn progress(&self, id: &str, progress: &Progress) -> Option<JobView> {
        self.update(id, |view| {
            view.phase = Some(progress.label.clone());
            view.progress = progress
                .total
                .filter(|total| *total > 0)
                .map(|total| (progress.done.min(total) as f64 / total as f64) * 100.0);
        })
    }

    pub fn list(&self) -> Vec<JobView> {
        let mut jobs: Vec<JobView> = self
            .jobs
            .lock()
            .map(|jobs| jobs.iter().map(|record| record.view.clone()).collect())
            .unwrap_or_default();
        jobs.sort_by_key(|job| std::cmp::Reverse(job.created_at));
        jobs.truncate(100);
        jobs
    }

    pub fn cancel(&self, id: &str) -> bool {
        let Ok(jobs) = self.jobs.lock() else {
            return false;
        };
        let Some(record) = jobs.iter().find(|record| record.view.id == id) else {
            return false;
        };
        if !record.view.cancellable
            || !matches!(record.view.status, JobStatus::Queued | JobStatus::Running)
        {
            return false;
        }
        record.cancel.store(true, Ordering::SeqCst);
        true
    }
}

impl Default for JobManager {
    fn default() -> Self {
        Self::new()
    }
}

pub struct JobReporter {
    app: AppHandle,
    manager: Arc<JobManager>,
    job_id: String,
    cancel: Arc<AtomicBool>,
}

impl JobReporter {
    fn new(
        app: AppHandle,
        manager: Arc<JobManager>,
        job_id: String,
        cancel: Arc<AtomicBool>,
    ) -> Self {
        Self {
            app,
            manager,
            job_id,
            cancel,
        }
    }

    fn emit(&self, event: &str, view: Option<JobView>) {
        if let Some(view) = view {
            let _ = self.app.emit(event, view);
        }
    }
}

impl Reporter for JobReporter {
    fn log(&self, level: LogLevel, message: &str) {
        let line = format!("[{}] {message}", level.label());
        let view = self.manager.push_log(&self.job_id, line);
        self.emit("job://update", view);
    }

    fn progress(&self, progress: &Progress) {
        let view = self.manager.progress(&self.job_id, progress);
        self.emit("job://update", view);
    }

    fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

pub struct DeviceLocks {
    locked: Mutex<HashSet<String>>,
}

impl DeviceLocks {
    #[must_use]
    pub fn new() -> Self {
        Self {
            locked: Mutex::new(HashSet::new()),
        }
    }

    pub fn try_lock(self: &Arc<Self>, key: String) -> Option<DeviceLockGuard> {
        let mut locked = self.locked.lock().ok()?;
        if locked.contains(&key) {
            return None;
        }
        locked.insert(key.clone());
        Some(DeviceLockGuard {
            locks: self.clone(),
            key,
        })
    }
}

impl Default for DeviceLocks {
    fn default() -> Self {
        Self::new()
    }
}

pub struct DeviceLockGuard {
    locks: Arc<DeviceLocks>,
    key: String,
}

impl Drop for DeviceLockGuard {
    fn drop(&mut self) {
        if let Ok(mut locked) = self.locks.locked.lock() {
            locked.remove(&self.key);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_job<F>(
    app: AppHandle,
    manager: Arc<JobManager>,
    service: Arc<ApplicationService>,
    locks: Arc<DeviceLocks>,
    lock_key: Option<String>,
    kind: &'static str,
    title: String,
    device: String,
    cancellable: bool,
    task: F,
) -> Result<String, String>
where
    F: FnOnce(Arc<ApplicationService>, Arc<JobReporter>) -> Result<Value, String> + Send + 'static,
{
    let guard =
        match lock_key {
            Some(key) => Some(locks.try_lock(key).ok_or_else(|| {
                "another operation is already running on this device".to_string()
            })?),
            None => None,
        };

    let (job_id, cancel) = manager.create(kind, &title, &device, cancellable);
    let reporter = Arc::new(JobReporter::new(
        app.clone(),
        manager.clone(),
        job_id.clone(),
        cancel,
    ));
    let job_id_thread = job_id.clone();
    let manager_thread = manager.clone();
    let app_thread = app.clone();

    std::thread::spawn(move || {
        let running = manager_thread.update(&job_id_thread, |view| {
            view.status = JobStatus::Running;
            view.started_at = Some(unix_now());
        });
        if let Some(view) = running {
            let _ = app_thread.emit("job://update", view);
        }

        let result = task(service, reporter.clone());
        let _guard = guard;

        let finished = match result {
            Ok(value) => {
                manager_thread.finish(&job_id_thread, JobStatus::Succeeded, Some(value), None)
            }
            Err(_error) if reporter.is_cancelled() => manager_thread.finish(
                &job_id_thread,
                JobStatus::Cancelled,
                None,
                Some("operation cancelled".into()),
            ),
            Err(error) => {
                manager_thread.push_log(&job_id_thread, error.clone());
                manager_thread.finish(&job_id_thread, JobStatus::Failed, None, Some(error))
            }
        };

        if let Some(view) = finished {
            let _ = app_thread.emit("job://finished", view);
        }
    });

    Ok(job_id)
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_lifecycle_is_visible_and_terminal_jobs_are_not_cancellable() {
        let manager = JobManager::new();
        let (id, flag) = manager.create("adb-info", "Read info", "SERIAL", true);

        let queued = manager.list();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].status, JobStatus::Queued);
        assert!(queued[0].cancellable);

        assert!(manager.cancel(&id));
        assert!(flag.load(Ordering::SeqCst));

        let finished = manager
            .finish(
                &id,
                JobStatus::Succeeded,
                Some(serde_json::json!({ "ok": true })),
                None,
            )
            .unwrap();
        assert_eq!(finished.status, JobStatus::Succeeded);
        assert_eq!(finished.progress, Some(100.0));
        assert!(finished.result.is_some());

        assert!(!manager.cancel(&id));
    }

    #[test]
    fn non_cancellable_jobs_reject_cancellation() {
        let manager = JobManager::new();
        let (id, flag) = manager.create("flash", "Flash boot", "SERIAL", false);
        assert!(!manager.cancel(&id));
        assert!(!flag.load(Ordering::SeqCst));
    }

    #[test]
    fn device_locks_are_exclusive_until_the_guard_drops() {
        let locks = Arc::new(DeviceLocks::new());
        let first = locks.try_lock("usb:1".into()).expect("first lock");
        assert!(locks.try_lock("usb:1".into()).is_none());
        assert!(locks.try_lock("usb:2".into()).is_some());
        drop(first);
        assert!(locks.try_lock("usb:1".into()).is_some());
    }
}
