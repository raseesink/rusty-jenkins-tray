//! Serialized discovery. Generations cancel obsolete work between bounded reads.
use crate::{
    config::ControllerCertificate,
    credentials::{ClientError, CredentialVault},
    jenkins::{DiscoveredJob, DiscoveryError},
    polling::WorkerError,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectsError {
    Client(ClientError),
    Discovery(DiscoveryError),
    Worker(WorkerError),
}
impl std::fmt::Display for ProjectsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Client(_) => "Unable to authenticate or connect for project discovery.",
            Self::Discovery(DiscoveryError::Cancelled) => "Project discovery cancelled.",
            Self::Discovery(DiscoveryError::LimitExceeded) => {
                "Project discovery exceeded its resource limit."
            }
            Self::Discovery(_) => {
                "Unable to load the complete project list. Try reloading projects."
            }
            Self::Worker(_) => "Project discovery stopped unexpectedly. Restart the application.",
        })
    }
}
impl std::error::Error for ProjectsError {}
pub trait DiscoverySource: Send {
    fn discover(
        &mut self,
        controller: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError>;
    fn discover_with_certificate(
        &mut self,
        controller: &str,
        _certificate: Option<&ControllerCertificate>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        self.discover(controller, cancelled)
    }
}
pub struct JenkinsDiscovery {
    vault: CredentialVault,
}
impl JenkinsDiscovery {
    pub fn new(vault: CredentialVault) -> Self {
        Self { vault }
    }
}
impl DiscoverySource for JenkinsDiscovery {
    fn discover(
        &mut self,
        controller: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        self.discover_with_certificate(controller, None, cancelled)
    }
    fn discover_with_certificate(
        &mut self,
        controller: &str,
        certificate: Option<&ControllerCertificate>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        self.vault
            .client_with_certificate(controller, Duration::from_secs(10), certificate)
            .map_err(ProjectsError::Client)?
            .discover_until(10_000, cancelled)
            .map_err(ProjectsError::Discovery)
    }
}
#[derive(Debug, Eq, PartialEq)]
pub struct DiscoveryUpdate {
    pub id: u64,
    pub controller: String,
    pub result: Result<Vec<DiscoveredJob>, ProjectsError>,
}
struct Request {
    id: u64,
    controller: String,
    certificate: Option<ControllerCertificate>,
}
#[derive(Default)]
struct Control {
    revision: AtomicU64,
    stop: AtomicBool,
}
pub struct DiscoveryWorker {
    commands: Sender<Request>,
    control: Arc<Control>,
    thread: Option<JoinHandle<()>>,
}
impl DiscoveryWorker {
    pub fn spawn(source: Box<dyn DiscoverySource>) -> (Self, Receiver<DiscoveryUpdate>) {
        let (commands, requests) = mpsc::channel::<Request>();
        let (publish, updates) = mpsc::channel();
        let control = Arc::new(Control::default());
        let worker_control = control.clone();
        let handle = thread::spawn(move || work(source, requests, publish, worker_control));
        (
            Self {
                commands,
                control,
                thread: Some(handle),
            },
            updates,
        )
    }
    pub fn request(&self, controller: &str) -> Result<u64, WorkerError> {
        self.request_with_certificate(controller, None)
    }
    pub(super) fn request_with_certificate(
        &self,
        controller: &str,
        certificate: Option<ControllerCertificate>,
    ) -> Result<u64, WorkerError> {
        if self.control.stop.load(Ordering::Acquire) {
            return Err(WorkerError::Closed);
        }
        let id = self.control.revision.fetch_add(1, Ordering::AcqRel) + 1;
        self.commands
            .send(Request {
                id,
                controller: controller.into(),
                certificate,
            })
            .map_err(|_| WorkerError::Closed)?;
        Ok(id)
    }
    pub fn cancel(&self) {
        self.control.revision.fetch_add(1, Ordering::AcqRel);
    }
    pub fn stop(&self) {
        self.control.stop.store(true, Ordering::Release);
        let _ = self.commands.send(Request {
            id: 0,
            controller: String::new(),
            certificate: None,
        });
    }
    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
    pub fn join(&mut self) -> Result<(), WorkerError> {
        self.stop();
        match self.thread.take() {
            Some(handle) => handle.join().map_err(|_| WorkerError::Panicked),
            None => Ok(()),
        }
    }
}
impl Drop for DiscoveryWorker {
    fn drop(&mut self) {
        let _ = self.join();
    }
}

struct CloseAdmission<'a>(&'a AtomicBool);
impl Drop for CloseAdmission<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}
fn work(
    mut source: Box<dyn DiscoverySource>,
    requests: Receiver<Request>,
    publish: Sender<DiscoveryUpdate>,
    control: Arc<Control>,
) {
    // Locals drop before parameters on normal exit and unwind. Close admission
    // before dropping publish can tell consumers the worker has disappeared.
    let _admission = CloseAdmission(&control.stop);
    while let Ok(mut request) = requests.recv() {
        for next in requests.try_iter() {
            request = next;
        }
        if control.stop.load(Ordering::Acquire) {
            break;
        }
        let cancelled = || {
            control.stop.load(Ordering::Acquire)
                || control.revision.load(Ordering::Acquire) != request.id
        };
        if cancelled() {
            continue;
        }
        let result = source.discover_with_certificate(
            &request.controller,
            request.certificate.as_ref(),
            &cancelled,
        );
        if cancelled() {
            continue;
        }
        if publish
            .send(DiscoveryUpdate {
                id: request.id,
                controller: request.controller,
                result,
            })
            .is_err()
        {
            break;
        }
    }
}
#[cfg(test)]
#[path = "../../tests/support/discovery_worker.rs"]
mod tests;
