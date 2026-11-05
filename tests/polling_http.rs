use keyring_core::{Entry, Error, api::CredentialStoreApi, mock};
use rusty_jenkins_tray::{
    BuildResult,
    config::Configuration,
    credentials::{ClientError, CredentialError, CredentialVault, Credentials},
    jenkins::{DiscoveredJob, JobEntry, ReadError},
    polling::{JenkinsSource, PollError, SnapshotSource, Worker},
};
use std::{
    any::Any,
    collections::HashMap,
    io::{Read, Write},
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

fn server(
    steps: Vec<(u16, &'static str, Option<&'static str>)>,
) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}/jenkins/", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        for (status, color, auth) in steps {
            let until = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < until);
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut bytes = vec![];
            while !bytes.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                bytes.push(byte[0]);
            }
            let request = String::from_utf8(bytes).unwrap();
            let actual = request.lines().find_map(|line| {
                let (key, value) = line.split_once(':')?;
                key.eq_ignore_ascii_case("authorization")
                    .then_some(value.trim())
            });
            assert_eq!(actual, auth);
            assert!(request.starts_with("GET /jenkins/job/"));
            let body = format!(r#"{{"name":"job","color":"{color}"}}"#);
            write!(
                stream,
                "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    (base, handle)
}

#[test]
fn clients_are_reused_within_a_batch_and_credentials_rotate_next_batch() {
    let (base, server) = server(vec![
        (200, "blue", Some("Basic dXNlcjp0b2tlbg==")),
        (200, "yellow", Some("Basic dXNlcjp0b2tlbg==")),
        (200, "red", Some("Basic dXNlcjpuZXctdG9rZW4=")),
    ]);
    let store = mock::Store::new().unwrap();
    let writer = CredentialVault::with_store(store.clone());
    writer
        .save(&base, &Credentials::new("user", "token").unwrap())
        .unwrap();
    let mut source = JenkinsSource::new(CredentialVault::with_store(store), Duration::from_secs(2));
    source.begin_refresh();
    assert_eq!(
        source
            .snapshot(&base, &format!("{base}job/a/"))
            .unwrap()
            .color,
        "blue"
    );
    writer
        .save(&base, &Credentials::new("user", "new-token").unwrap())
        .unwrap();
    assert_eq!(
        source
            .snapshot(&base, &format!("{base}job/b/"))
            .unwrap()
            .color,
        "yellow"
    );
    source.begin_refresh();
    assert_eq!(
        source
            .snapshot(&base, &format!("{base}job/a/"))
            .unwrap()
            .color,
        "red"
    );
    server.join().unwrap();
}

struct Unavailable(Arc<AtomicU64>);
impl CredentialStoreApi for Unavailable {
    fn vendor(&self) -> String {
        "test".into()
    }
    fn id(&self) -> String {
        "unavailable".into()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn build(
        &self,
        _: &str,
        _: &str,
        _: Option<&HashMap<&str, &str>>,
    ) -> keyring_core::Result<Entry> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err(Error::NoStorageAccess(Box::new(std::io::Error::other(
            "secret",
        ))))
    }
}
#[test]
fn client_setup_failures_are_cached_only_for_the_current_batch() {
    let count = Arc::new(AtomicU64::new(0));
    let vault = CredentialVault::with_store(Arc::new(Unavailable(count.clone())));
    let mut source = JenkinsSource::new(vault, Duration::from_secs(1));
    for batch in 1..=2 {
        source.begin_refresh();
        for job in ["a", "b"] {
            assert_eq!(
                source.snapshot(
                    "https://ci.example/",
                    &format!("https://ci.example/job/{job}/")
                ),
                Err(PollError::Client(ClientError::Credentials(
                    CredentialError::Unavailable
                )))
            );
        }
        assert_eq!(count.load(Ordering::SeqCst), batch);
    }
    let mut source = JenkinsSource::new(
        CredentialVault::with_store(mock::Store::new().unwrap()),
        Duration::ZERO,
    );
    source.begin_refresh();
    assert_eq!(
        source.snapshot("https://ci.example/", "https://ci.example/job/a/"),
        Err(PollError::Client(ClientError::Client(
            ReadError::InvalidTimeout
        )))
    );
}

#[test]
fn controllers_with_identical_job_paths_keep_credentials_and_results_separate() {
    let (first, first_server) = server(vec![(503, "red", Some("Basic dXNlcjph"))]);
    let (second, second_server) = server(vec![(200, "blue", Some("Basic dXNlcjpi"))]);
    let vault = CredentialVault::with_store(mock::Store::new().unwrap());
    let mut config = Configuration::default();
    for (base, token) in [(&first, "a"), (&second, "b")] {
        vault
            .save(base, &Credentials::new("user", token).unwrap())
            .unwrap();
        config.add_server(base, token).unwrap();
        config
            .set_selected(
                base,
                &[DiscoveredJob {
                    path: vec![token.into(), "same job".into()],
                    job: JobEntry {
                        name: "same job".into(),
                        url: format!("{base}job/same/"),
                        class: None,
                        color: None,
                    },
                }],
                true,
            )
            .unwrap();
    }
    let (mut worker, events) = Worker::spawn(
        config,
        Box::new(JenkinsSource::new(vault, Duration::from_secs(2))),
    );
    let report = events.recv_timeout(Duration::from_secs(3)).unwrap().report;
    worker.shutdown().unwrap();
    first_server.join().unwrap();
    second_server.join().unwrap();
    assert_eq!(report.jobs.len(), 2);
    for (key, view) in report.jobs {
        assert_eq!(key.relative_url, "job/same/");
        if key.controller == first {
            assert_eq!(view.error, Some(PollError::Read(ReadError::Http(503))));
            assert!(view.snapshot.is_none());
        } else {
            assert_eq!(key.controller, second);
            assert!(view.error.is_none());
            assert_eq!(view.snapshot.unwrap().color, "blue");
        }
    }
}

#[test]
fn worker_connects_saved_selection_vault_http_and_tray_while_other_jobs_fail() {
    let (base, server) = server(vec![(503, "blue", None), (200, "blue", None)]);
    let mut config = Configuration::default();
    config.add_server(&base, "Fixture").unwrap();
    let jobs: Vec<_> = ["a", "b"]
        .into_iter()
        .map(|name| DiscoveredJob {
            path: vec!["folder".into(), name.into()],
            job: JobEntry {
                name: name.into(),
                url: format!("{base}job/{name}/"),
                class: None,
                color: Some("blue".into()),
            },
        })
        .collect();
    config.set_selected(&base, &jobs, true).unwrap();
    let source = JenkinsSource::new(
        CredentialVault::with_store(mock::Store::new().unwrap()),
        Duration::from_secs(2),
    );
    let (mut worker, events) = Worker::spawn(config, Box::new(source));
    let report = events.recv_timeout(Duration::from_secs(3)).unwrap().report;
    worker.shutdown().unwrap();
    server.join().unwrap();
    assert_eq!(report.jobs.len(), 2);
    assert_eq!(report.tray.result, BuildResult::Indeterminate);
    let mut views = report.jobs.values();
    assert_eq!(
        views.next().unwrap().error,
        Some(PollError::Read(ReadError::Http(503)))
    );
    assert!(views.next().unwrap().error.is_none());
}

#[test]
fn discovery_source_uses_controller_credentials_and_keeps_errors_explicit() {
    use rusty_jenkins_tray::desktop::projects::{DiscoverySource, JenkinsDiscovery, ProjectsError};
    use rusty_jenkins_tray::jenkins::DiscoveryError;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}/jenkins/", listener.local_addr().unwrap());
    let fixture = thread::spawn(move || {
        for auth in [Some("Basic dXNlcjp0b2tlbg=="), None] {
            let until = Instant::now() + Duration::from_secs(3);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < until);
                        thread::yield_now();
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut bytes = vec![];
            while !bytes.ends_with(b"\r\n\r\n") {
                let mut b = [0];
                stream.read_exact(&mut b).unwrap();
                bytes.push(b[0]);
            }
            let request = String::from_utf8(bytes).unwrap();
            assert!(request.starts_with("GET /jenkins/api/json?"));
            let actual = request.lines().find_map(|line| {
                let (key, value) = line.split_once(':')?;
                key.eq_ignore_ascii_case("authorization")
                    .then_some(value.trim())
            });
            assert_eq!(actual, auth);
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{{\"jobs\":[]}}"
            )
            .unwrap();
        }
    });
    let store = mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store.clone());
    vault
        .save(&base, &Credentials::new("user", "token").unwrap())
        .unwrap();
    let mut source = JenkinsDiscovery::new(vault.clone());
    assert_eq!(source.discover(&base, &|| false), Ok(vec![]));
    vault.delete(&base).unwrap();
    assert_eq!(source.discover(&base, &|| false), Ok(vec![]));
    fixture.join().unwrap();
    assert_eq!(
        source.discover(&base, &|| true),
        Err(ProjectsError::Discovery(DiscoveryError::Cancelled))
    );
    vault
        .save(&base, &Credentials::new("user", "token").unwrap())
        .unwrap();
    let entry = store
        .search(&HashMap::from([(
            "service",
            rusty_jenkins_tray::credentials::SERVICE,
        )]))
        .unwrap()
        .pop()
        .unwrap();
    entry
        .as_any()
        .downcast_ref::<mock::Cred>()
        .unwrap()
        .set_error(Error::NoStorageAccess(Box::new(std::io::Error::other(
            "private backend",
        ))));
    assert_eq!(
        source.discover(&base, &|| false),
        Err(ProjectsError::Client(ClientError::Credentials(
            CredentialError::Unavailable
        )))
    );
    assert_eq!(
        source.discover("https://user:secret@ci.example/", &|| false),
        Err(ProjectsError::Client(ClientError::Credentials(
            CredentialError::InvalidUrl
        )))
    );
    for error in [
        ProjectsError::Client(ClientError::Credentials(CredentialError::Unavailable)),
        ProjectsError::Discovery(DiscoveryError::Read(ReadError::Transport)),
    ] {
        assert!(!error.to_string().contains("secret"));
    }
}
