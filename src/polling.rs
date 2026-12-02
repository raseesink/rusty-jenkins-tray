//! Selected-job monitoring state and background polling. Blocking source calls
//! belong to the worker, never a desktop event thread.

use crate::{
    BuildResult, BuildStatus, aggregate,
    config::{Configuration, ControllerCertificate},
    credentials::{ClientError, CredentialVault},
    jenkins::{JenkinsClient, JobSnapshot, ReadError},
};
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
mod worker;
pub use worker::{Worker, WorkerError, WorkerUpdate};

pub const REFRESH_INTERVAL: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PollError {
    Client(ClientError),
    Read(ReadError),
    Cancelled,
}

pub trait SnapshotSource: Send {
    fn begin_refresh(&mut self);
    fn snapshot(&mut self, controller: &str, job: &str) -> Result<JobSnapshot, PollError>;
    fn snapshot_with_certificate(
        &mut self,
        controller: &str,
        job: &str,
        _certificate: Option<&ControllerCertificate>,
    ) -> Result<JobSnapshot, PollError> {
        self.snapshot(controller, job)
    }
}

pub struct JenkinsSource {
    vault: CredentialVault,
    timeout: Duration,
    clients: BTreeMap<String, Result<JenkinsClient, ClientError>>,
}
impl JenkinsSource {
    pub fn new(vault: CredentialVault, timeout: Duration) -> Self {
        Self {
            vault,
            timeout,
            clients: BTreeMap::new(),
        }
    }
}
impl SnapshotSource for JenkinsSource {
    fn begin_refresh(&mut self) {
        self.clients.clear();
    }
    fn snapshot(&mut self, controller: &str, job: &str) -> Result<JobSnapshot, PollError> {
        self.snapshot_with_certificate(controller, job, None)
    }
    fn snapshot_with_certificate(
        &mut self,
        controller: &str,
        job: &str,
        certificate: Option<&ControllerCertificate>,
    ) -> Result<JobSnapshot, PollError> {
        let client = self.clients.entry(controller.into()).or_insert_with(|| {
            self.vault
                .client_with_certificate(controller, self.timeout, certificate)
        });
        client
            .as_ref()
            .map_err(|error| PollError::Client(*error))?
            .snapshot(job)
            .map_err(PollError::Read)
    }
}

#[derive(Default)]
pub struct PollControl {
    cancel: AtomicBool,
    stop: AtomicBool,
}
impl PollControl {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }
    fn interrupted(&self) -> bool {
        self.cancel.load(Ordering::Acquire) || self.stop.load(Ordering::Acquire)
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct JobKey {
    pub controller: String,
    pub relative_url: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobView {
    pub path: Vec<String>,
    pub snapshot: Option<JobSnapshot>,
    pub last_success: Option<Duration>,
    pub error: Option<PollError>,
}
impl JobView {
    pub fn status(&self) -> BuildStatus {
        let previous = self
            .snapshot
            .as_ref()
            .map(JobSnapshot::status)
            .unwrap_or(BuildStatus {
                result: BuildResult::Unknown,
                building: false,
                stuck: false,
            });
        if self.error.is_some() {
            BuildStatus {
                result: previous.result.max(BuildResult::Indeterminate),
                building: false,
                stuck: false,
            }
        } else {
            previous
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PollReport {
    pub started_at: Duration,
    pub completed_at: Duration,
    pub cancelled: bool,
    pub jobs: BTreeMap<JobKey, JobView>,
    pub tray: BuildStatus,
}

#[derive(Default)]
pub struct Poller {
    jobs: BTreeMap<JobKey, JobView>,
    certificates: BTreeMap<String, ControllerCertificate>,
}
impl Poller {
    pub fn refresh(
        &mut self,
        config: &Configuration,
        source: &mut dyn SnapshotSource,
        control: &PollControl,
        now: &dyn Fn() -> Duration,
    ) -> PollReport {
        let started_at = now();
        let mut baseline = BTreeMap::new();
        let mut certificates = BTreeMap::new();
        for (controller, settings) in config.servers() {
            let certificate = config.controller_certificate(controller);
            if let Some(certificate) = certificate {
                certificates.insert(controller.clone(), certificate.clone());
            }
            let same_trust = self.certificates.get(controller) == certificate;
            for (relative_url, path) in &settings.selected {
                let key = JobKey {
                    controller: controller.clone(),
                    relative_url: relative_url.clone(),
                };
                let old = self.jobs.get(&key).filter(|_| same_trust);
                let view = JobView {
                    path: path.clone(),
                    snapshot: old.and_then(|view| view.snapshot.clone()),
                    last_success: old.and_then(|view| view.last_success),
                    error: Some(PollError::Cancelled),
                };
                baseline.insert(key, view);
            }
        }
        let mut staged = baseline.clone();
        source.begin_refresh();
        for (key, view) in &mut staged {
            if control.interrupted() {
                break;
            }
            let result = source.snapshot_with_certificate(
                &key.controller,
                &format!("{}{}", key.controller, key.relative_url),
                certificates.get(&key.controller),
            );
            if control.interrupted() {
                break;
            }
            match result {
                Ok(snapshot) => {
                    view.snapshot = Some(snapshot);
                    view.last_success = Some(now());
                    view.error = None;
                }
                Err(error) => view.error = Some(error),
            }
        }
        let cancelled = control.interrupted();
        self.jobs = if cancelled { baseline } else { staged };
        self.certificates = certificates;
        let tray = aggregate(self.jobs.values().map(JobView::status));
        PollReport {
            started_at,
            cancelled,
            jobs: self.jobs.clone(),
            tray,
            completed_at: now(),
        }
    }
}

pub fn next_refresh_delay(completed: Duration, now: Duration, interval: Duration) -> Duration {
    completed.saturating_add(interval).saturating_sub(now)
}
