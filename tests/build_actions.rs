use rusty_jenkins_tray::{
    config::Configuration,
    credentials::{ClientError, CredentialError, CredentialVault, Credentials, SERVICE},
    desktop::builds::{BuildActions, BuildError, BuildSource, JenkinsBuildSource},
    jenkins::{DiscoveredJob, JobEntry, TriggerError},
    polling::JobKey,
};
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
fn selected() -> (Configuration, JobKey) {
    let mut c = Configuration::default();
    let controller = c.add_server("https://ci.example/jenkins/", "CI").unwrap();
    c.set_selected(
        &controller,
        &[DiscoveredJob {
            path: vec!["api".into()],
            job: JobEntry {
                name: "api".into(),
                url: format!("{controller}job/api/"),
                class: None,
                color: None,
            },
        }],
        true,
    )
    .unwrap();
    (
        c,
        JobKey {
            controller,
            relative_url: "job/api/".into(),
        },
    )
}
struct Gated {
    entered: mpsc::Sender<JobKey>,
    release: Mutex<mpsc::Receiver<()>>,
    result: Result<(), BuildError>,
}
impl BuildSource for Gated {
    fn cancel_queue(
        &self,
        key: &JobKey,
        id: u64,
    ) -> Result<(), rusty_jenkins_tray::desktop::builds::BuildError> {
        self.abort(key, id)
    }
    fn abort(&self, key: &JobKey, _: u64) -> Result<(), BuildError> {
        self.trigger(key)
    }
    fn trigger(&self, key: &JobKey) -> Result<(), BuildError> {
        self.entered.send(key.clone()).unwrap();
        self.release.lock().unwrap().recv().unwrap();
        self.result
    }
}
fn gated(
    result: Result<(), BuildError>,
) -> (BuildActions, mpsc::Receiver<JobKey>, mpsc::Sender<()>) {
    let (entered, started) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    (
        BuildActions::new(Arc::new(Gated {
            entered,
            release: Mutex::new(wait),
            result,
        })),
        started,
        release,
    )
}
fn finish(a: &mut BuildActions) -> bool {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !a.is_finished() {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    a.poll()
}
#[test]
fn background_submission_is_single_and_captures_identity_without_blocking() {
    let (mut a, started, release) = gated(Ok(()));
    let (mut c, key) = selected();
    assert!(a.can_submit());
    assert!(a.is_finished());
    assert!(!a.poll());
    a.request(key.clone(), &c).unwrap();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    assert!(!a.can_submit());
    assert!(!a.is_finished());
    assert!(!a.poll());
    assert_eq!(a.pending_key(), Some(&key));
    assert_eq!(a.request(key.clone(), &c), Err(BuildError::Busy));
    c.clear_selected(&key.controller).unwrap();
    release.send(()).unwrap();
    assert!(finish(&mut a));
    assert_eq!(a.last, Some((key.clone(), Ok(()))));
    assert!(a.can_submit());
    assert_eq!(a.request(key.clone(), &c), Err(BuildError::NotSelected));
    a.stop();
    assert!(!a.can_submit());
    assert_eq!(a.request(key, &c), Err(BuildError::Stopped));
    a.join();
}
#[test]
fn failure_shutdown_and_drop_finish_accepted_work() {
    for dropping in [false, true] {
        let (mut a, started, release) = gated(Err(BuildError::Trigger(TriggerError::Uncertain)));
        let (c, key) = selected();
        a.request(key.clone(), &c).unwrap();
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        a.stop();
        assert!(!a.is_finished());
        release.send(()).unwrap();
        if dropping {
            drop(a);
        } else {
            a.join();
            assert_eq!(
                a.last,
                Some((key, Err(BuildError::Trigger(TriggerError::Uncertain))))
            );
            assert!(!a.poll());
        }
    }
}
struct Panics;
impl BuildSource for Panics {
    fn cancel_queue(
        &self,
        key: &JobKey,
        id: u64,
    ) -> Result<(), rusty_jenkins_tray::desktop::builds::BuildError> {
        self.abort(key, id)
    }
    fn abort(&self, key: &JobKey, _: u64) -> Result<(), BuildError> {
        self.trigger(key)
    }
    fn trigger(&self, _: &JobKey) -> Result<(), BuildError> {
        panic!("secret backend payload")
    }
}
#[test]
fn panic_is_uncertain_and_redacted_and_invalid_jobs_never_start() {
    let (c, key) = selected();
    let mut a = BuildActions::new(Arc::new(Panics));
    let mut other = key.clone();
    other.controller = "https://foreign.example/".into();
    assert_eq!(a.request(other, &c), Err(BuildError::NotSelected));
    a.request(key.clone(), &c).unwrap();
    assert!(!finish(&mut a));
    assert_eq!(a.last, Some((key, Err(BuildError::Worker))));
    for error in [
        BuildError::Busy,
        BuildError::NotSelected,
        BuildError::Stopped,
        BuildError::InvalidJob,
        BuildError::Worker,
        BuildError::Client(ClientError::Credentials(CredentialError::Unavailable)),
        BuildError::Trigger(TriggerError::Uncertain),
        BuildError::Trigger(TriggerError::Http(403)),
    ] {
        assert!(!error.to_string().contains("secret"));
    }
    let _: &dyn std::error::Error = &BuildError::Worker;
}
#[test]
fn vault_backend_preserves_absence_failure_and_current_token() {
    use keyring_core::{api::CredentialStoreApi, mock};
    use std::{
        collections::HashMap,
        io::{Read, Write},
        net::TcpListener,
    };
    let store = mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store.clone());
    let backend = JenkinsBuildSource::new(vault.clone());
    let (_, mut key) = selected();
    key.relative_url = "../escape/".into();
    assert_eq!(backend.trigger(&key), Err(BuildError::InvalidJob));
    key.relative_url = "job/api/".into();
    vault
        .save(&key.controller, &Credentials::new("user", "old").unwrap())
        .unwrap();
    let entry = store
        .search(&HashMap::from([("service", SERVICE)]))
        .unwrap()
        .pop()
        .unwrap();
    entry
        .as_any()
        .downcast_ref::<mock::Cred>()
        .unwrap()
        .set_error(keyring_core::Error::PlatformFailure(Box::new(
            std::io::Error::other("secret"),
        )));
    assert_eq!(
        backend.trigger(&key),
        Err(BuildError::Client(ClientError::Credentials(
            CredentialError::Unavailable
        )))
    );
    for token in [false, true] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        key.controller = format!("http://{}/jenkins/", listener.local_addr().unwrap());
        if token {
            vault
                .save(&key.controller, &Credentials::new("user", "old").unwrap())
                .unwrap();
            vault
                .save(&key.controller, &Credentials::new("user", "new").unwrap())
                .unwrap();
        }
        let handle = thread::spawn(move || {
            let mut seen = Vec::new();
            for code in if token { vec![201] } else { vec![404, 201] } {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut bytes = Vec::new();
                while !bytes.ends_with(b"\r\n\r\n") {
                    let mut b = [0];
                    stream.read_exact(&mut b).unwrap();
                    bytes.push(b[0]);
                }
                seen.push(String::from_utf8(bytes).unwrap());
                write!(
                    stream,
                    "HTTP/1.1 {code} Test\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                )
                .unwrap();
            }
            seen
        });
        assert_eq!(backend.trigger(&key), Ok(()));
        let seen = handle.join().unwrap();
        assert_eq!(
            seen.last()
                .unwrap()
                .to_lowercase()
                .contains("authorization: basic dxnlcjpuzxc="),
            token
        );
    }
    // A backend HTTP failure remains typed rather than reporting acceptance.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    key.controller = format!("http://{}/", listener.local_addr().unwrap());
    vault
        .save(&key.controller, &Credentials::new("user", "token").unwrap())
        .unwrap();
    let server = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut bytes = Vec::new();
        while !bytes.ends_with(b"\r\n\r\n") {
            let mut b = [0];
            s.read_exact(&mut b).unwrap();
            bytes.push(b[0]);
        }
        s.write_all(b"HTTP/1.1 403 Test\r\nContent-Length: 0\r\n\r\n")
            .unwrap();
    });
    assert_eq!(
        backend.trigger(&key),
        Err(BuildError::Trigger(TriggerError::Http(403)))
    );
    server.join().unwrap();
}
