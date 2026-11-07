use rusty_jenkins_tray::{
    desktop::projects::{DiscoverySource, DiscoveryWorker, ProjectsError},
    jenkins::{DiscoveredJob, DiscoveryError, ReadError},
    polling::WorkerError,
};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};
struct Gate {
    started: Sender<String>,
    release: Receiver<()>,
}
impl DiscoverySource for Gate {
    fn discover(
        &mut self,
        controller: &str,
        _: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        self.started.send(controller.into()).unwrap();
        self.release.recv_timeout(Duration::from_secs(3)).unwrap();
        Ok(vec![])
    }
}
#[test]
fn superseded_requests_coalesce_and_stop_is_nonblocking() {
    let (started, reads) = mpsc::channel();
    let (release, waits) = mpsc::channel();
    let (mut worker, updates) = DiscoveryWorker::spawn(Box::new(Gate {
        started,
        release: waits,
    }));
    worker.request("https://a.example/").unwrap();
    assert_eq!(
        reads.recv_timeout(Duration::from_secs(3)).unwrap(),
        "https://a.example/"
    );
    worker.request("https://b.example/").unwrap();
    let latest = worker.request("https://c.example/").unwrap();
    release.send(()).unwrap();
    assert_eq!(
        reads.recv_timeout(Duration::from_secs(3)).unwrap(),
        "https://c.example/"
    );
    release.send(()).unwrap();
    let update = updates.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(
        (update.id, update.controller.as_str(), update.result),
        (latest, "https://c.example/", Ok(vec![]))
    );
    worker.request("https://d.example/").unwrap();
    reads.recv_timeout(Duration::from_secs(3)).unwrap();
    worker.stop();
    assert!(!worker.is_finished());
    assert_eq!(
        worker.request("https://e.example/"),
        Err(WorkerError::Closed)
    );
    release.send(()).unwrap();
    worker.join().unwrap();
    worker.join().unwrap();
    assert!(worker.is_finished());
    assert!(updates.recv().is_err());
}
struct PanicSource;
impl DiscoverySource for PanicSource {
    fn discover(
        &mut self,
        _: &str,
        _: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        panic!("private test panic");
    }
}
#[test]
fn panic_and_errors_remain_typed_and_redacted() {
    let (mut worker, updates) = DiscoveryWorker::spawn(Box::new(PanicSource));
    worker.request("https://a.example/").unwrap();
    assert!(updates.recv_timeout(Duration::from_secs(3)).is_err());
    assert_eq!(
        worker.request("https://a.example/"),
        Err(WorkerError::Closed)
    );
    assert_eq!(worker.join(), Err(WorkerError::Panicked));
    for error in [
        ProjectsError::Worker(WorkerError::Closed),
        ProjectsError::Discovery(DiscoveryError::Cancelled),
        ProjectsError::Discovery(DiscoveryError::LimitExceeded),
    ] {
        assert!(!error.to_string().contains("private"));
    }
}

#[test]
fn discovery_read_failures_have_fixed_recoverable_feedback() {
    let error = ProjectsError::Discovery(DiscoveryError::Read(ReadError::Transport));
    assert_eq!(
        error.to_string(),
        "Unable to load the complete project list. Try reloading projects."
    );
}
