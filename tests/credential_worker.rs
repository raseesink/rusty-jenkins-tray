use rusty_jenkins_tray::{
    credentials::{CredentialError, CredentialVault, Credentials},
    desktop::authentication::{CredentialBackend, CredentialCommand, CredentialWorker},
    polling::WorkerError,
};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};
#[test]
fn worker_reads_presence_saves_replaces_forgets_and_drains_before_exit() {
    let store = keyring_core::mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store);
    let (mut worker, updates) = CredentialWorker::spawn(Box::new(vault.clone()));
    let url = "https://ci.example/";
    worker.request(url, CredentialCommand::Inspect).unwrap();
    assert_eq!(
        updates.recv_timeout(Duration::from_secs(3)).unwrap().result,
        Ok(false)
    );
    worker
        .request(
            url,
            CredentialCommand::Save(Credentials::new("user", "token").unwrap()),
        )
        .unwrap();
    assert_eq!(
        updates.recv_timeout(Duration::from_secs(3)).unwrap().result,
        Ok(true)
    );
    assert_eq!(vault.load(url).unwrap().unwrap().token(), "token");
    worker
        .request(
            url,
            CredentialCommand::Save(Credentials::new("replacement", "new-token").unwrap()),
        )
        .unwrap();
    worker.request(url, CredentialCommand::Forget).unwrap();
    worker.stop();
    assert_eq!(
        worker.request(url, CredentialCommand::Inspect),
        Err(WorkerError::Closed)
    );
    worker.join().unwrap();
    worker.join().unwrap();
    assert!(worker.is_finished());
    let results: Vec<_> = updates.iter().map(|u| u.result).collect();
    assert_eq!(results, vec![Ok(true), Ok(false)]);
    assert!(vault.load(url).unwrap().is_none());
}
struct Gate {
    started: mpsc::Sender<()>,
    release: mpsc::Receiver<()>,
    finished: mpsc::Sender<()>,
}
impl CredentialBackend for Gate {
    fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
        Ok(false)
    }
    fn save(&mut self, _: &str, _: &Credentials) -> Result<(), CredentialError> {
        self.started.send(()).unwrap();
        self.release.recv_timeout(Duration::from_secs(3)).unwrap();
        self.finished.send(()).unwrap();
        Ok(())
    }
    fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
        Ok(())
    }
}
#[test]
fn accepted_mutation_finishes_even_if_its_consumer_closes() {
    let (started, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let (finished, done) = mpsc::channel();
    let (mut worker, updates) = CredentialWorker::spawn(Box::new(Gate {
        started,
        release: wait,
        finished,
    }));
    worker
        .request(
            "https://ci.example/",
            CredentialCommand::Save(Credentials::new("user", "token").unwrap()),
        )
        .unwrap();
    ready.recv_timeout(Duration::from_secs(3)).unwrap();
    drop(updates);
    worker.stop();
    assert!(!worker.is_finished());
    release.send(()).unwrap();
    worker.join().unwrap();
    done.recv_timeout(Duration::from_secs(3)).unwrap();
}
struct Panic;
impl CredentialBackend for Panic {
    fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
        panic!("injected backend panic")
    }
    fn save(&mut self, _: &str, _: &Credentials) -> Result<(), CredentialError> {
        unreachable!()
    }
    fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
        unreachable!()
    }
}
#[test]
fn panic_and_invalid_endpoint_fail_without_claiming_success() {
    let (mut worker, updates) = CredentialWorker::spawn(Box::new(Panic));
    worker
        .request("https://ci.example/", CredentialCommand::Inspect)
        .unwrap();
    assert!(matches!(
        updates.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
    // The update sender can disconnect before the command receiver is dropped.
    let deadline = Instant::now() + Duration::from_secs(3);
    while !worker.is_finished() {
        assert!(
            Instant::now() < deadline,
            "panicked worker did not terminate"
        );
        std::thread::yield_now();
    }
    assert_eq!(
        worker.request("https://ci.example/", CredentialCommand::Forget),
        Err(WorkerError::Closed)
    );
    assert_eq!(worker.join(), Err(WorkerError::Panicked));
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let (mut worker, updates) = CredentialWorker::spawn(Box::new(vault));
    for command in [
        CredentialCommand::Inspect,
        CredentialCommand::Save(Credentials::new("user", "token").unwrap()),
        CredentialCommand::Forget,
    ] {
        worker
            .request("https://user:secret@ci.example/", command)
            .unwrap();
        assert_eq!(
            updates.recv_timeout(Duration::from_secs(3)).unwrap().result,
            Err(CredentialError::InvalidUrl)
        );
    }
}
