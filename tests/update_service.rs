#[path = "support/update_https.rs"]
mod https;
use rusty_jenkins_tray::release::{
    Target, VerifiedRelease,
    service::{CheckSource, Error, State, UpdateService},
    transport::TransportError,
    verify_release,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

type Outcome = Result<Option<VerifiedRelease>, Error>;
struct Source {
    calls: Arc<AtomicUsize>,
    results: Mutex<mpsc::Receiver<Outcome>>,
}
impl CheckSource for Source {
    fn check(&self, _: &AtomicBool) -> Outcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.results.lock().unwrap().recv().unwrap()
    }
}
fn setup() -> (UpdateService, Arc<AtomicUsize>, mpsc::Sender<Outcome>) {
    let (tx, rx) = mpsc::channel();
    let calls = Arc::new(AtomicUsize::new(0));
    (
        UpdateService::new(Arc::new(Source {
            calls: calls.clone(),
            results: Mutex::new(rx),
        })),
        calls,
        tx,
    )
}
fn finish(service: &mut UpdateService, elapsed: u64, now: u64) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        service.tick(Duration::from_secs(elapsed), now);
        if service.state() != State::Checking {
            break;
        }
        assert!(Instant::now() < deadline, "check worker did not finish");
        std::thread::yield_now();
    }
}
fn release() -> VerifiedRelease {
    let (bytes, sig, key) = https::signed_metadata(b"archive", "https://updates.test/archive.zip");
    verify_release(
        &bytes,
        sig.as_slice().try_into().unwrap(),
        &key,
        "0.1.0",
        Target::WindowsX64,
        1500,
    )
    .unwrap()
    .unwrap()
}

#[test]
fn automatic_policy_preserves_manual_admission_and_pending_completion() {
    let (mut service, calls, tx) = setup();
    service.set_automatic(false);
    service.set_automatic(false);
    assert!(!service.automatic());
    assert!(!service.message().contains("scheduled"));
    service.tick(Duration::from_secs(10000), 1500);
    assert_eq!(service.state(), State::Idle);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(service.request());
    tx.send(Ok(None)).unwrap();
    finish(&mut service, 10001, 1500);
    service.tick(Duration::from_secs(20000), 1500);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    service.set_automatic(true);
    service.tick(Duration::from_secs(20000), 1500);
    assert_eq!(service.state(), State::Checking);
    service.set_automatic(false);
    service.set_automatic(true);
    assert!(!service.request());
    tx.send(Ok(None)).unwrap();
    finish(&mut service, 20001, 1500);
    service.tick(Duration::from_secs(23600), 1500);
    assert_eq!(service.state(), State::Current);
    service.set_automatic(false);
    service.tick(Duration::from_secs(23601), 1500);
    assert_eq!(service.state(), State::Current);
    service.stop();
    service.set_automatic(true);
    service.tick(Duration::from_secs(50000), 1500);
    assert_eq!(service.state(), State::Stopped);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn disabling_does_not_cancel_accepted_work_or_remove_its_authenticated_offer() {
    struct Gate(Mutex<mpsc::Receiver<()>>, mpsc::Sender<bool>);
    impl CheckSource for Gate {
        fn check(&self, cancelled: &AtomicBool) -> Outcome {
            self.0
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(2))
                .unwrap();
            self.1.send(cancelled.load(Ordering::Acquire)).unwrap();
            Ok(Some(release()))
        }
    }
    let (resume, blocked) = mpsc::channel();
    let (observed, token) = mpsc::channel();
    let mut service = UpdateService::new(Arc::new(Gate(Mutex::new(blocked), observed)));
    assert!(service.request());
    service.set_automatic(false);
    resume.send(()).unwrap();
    finish(&mut service, 1, 1500);
    assert!(!token.recv_timeout(Duration::from_secs(2)).unwrap());
    assert_eq!(service.state(), State::Available);
    assert_eq!(service.version().unwrap().to_string(), "1.0.0");
    service.tick(Duration::from_secs(10000), 1500);
    assert_eq!(service.state(), State::Available);
}

#[test]
fn startup_hourly_and_manual_checks_share_one_completion_relative_slot() {
    let (mut service, calls, tx) = setup();
    assert_eq!(service.state(), State::Idle);
    assert!(service.message().contains("scheduled"));
    service.tick(Duration::ZERO, 1500);
    assert_eq!(service.state(), State::Checking);
    assert!(!service.request());
    service.tick(Duration::from_secs(9000), 1500);
    assert!(!service.request());
    tx.send(Ok(None)).unwrap();
    finish(&mut service, 9000, 1500);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(service.state(), State::Current);
    assert!(service.message().contains("Last check"));
    service.tick(Duration::from_secs(12599), 1500);
    assert_eq!(service.state(), State::Current);
    service.tick(Duration::from_secs(12600), 1500);
    assert_eq!(service.state(), State::Checking);
    tx.send(Err(Error::Transport(TransportError::Network)))
        .unwrap();
    finish(&mut service, 12601, 1500);
    assert!(matches!(service.state(), State::Failed(_)));
    assert!(service.request());
    tx.send(Ok(Some(release()))).unwrap();
    finish(&mut service, 12602, 1500);
    assert_eq!(service.state(), State::Available);
    assert!(service.message().contains("1.0.0"));
    assert_eq!(service.version().unwrap().to_string(), "1.0.0");
    assert!(service.request());
    assert!(service.version().is_none());
    tx.send(Ok(None)).unwrap();
    finish(&mut service, 12603, 1500);
    assert_eq!(calls.load(Ordering::SeqCst), 4);
}

#[test]
fn offers_expire_and_late_shutdown_results_never_return() {
    for now in [999, 2000] {
        let (mut service, _, tx) = setup();
        assert!(service.request());
        tx.send(Ok(Some(release()))).unwrap();
        finish(&mut service, 1, 1500);
        service.tick(Duration::from_secs(2), now);
        assert!(service.version().is_none());
        assert!(matches!(service.state(), State::Failed(_)));
    }
    let (mut service, _, tx) = setup();
    assert!(service.request());
    service.stop();
    assert!(!service.request());
    assert!(!service.is_finished());
    tx.send(Ok(Some(release()))).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !service.is_finished() {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    // Consume the late result through the normal tick path, rather than discarding it in join.
    service.tick(Duration::from_secs(10000), 1500);
    service.join();
    service.tick(Duration::from_secs(10000), 1500);
    assert_eq!(service.state(), State::Stopped);
    assert!(service.message().contains("stopped"));
    assert!(service.version().is_none());
    assert!(service.is_finished());
}

#[test]
fn build_trust_is_all_or_none_and_never_falls_back_to_a_legacy_feed() {
    let key = "11".repeat(32);
    for (manifest, signature, key, os, arch, expected) in [
        (None, None, None, "macos", "aarch64", State::Unconfigured),
        (
            Some("https://updates.test/m"),
            None,
            None,
            "macos",
            "aarch64",
            State::ConfigurationError,
        ),
        (
            Some("https://updates.test/m"),
            Some("https://updates.test/s"),
            Some(key.as_str()),
            "linux",
            "x86_64",
            State::ConfigurationError,
        ),
        (
            Some("http://updates.test/m"),
            Some("https://updates.test/s"),
            Some(key.as_str()),
            "windows",
            "x86_64",
            State::ConfigurationError,
        ),
        (
            Some("https://updates.test/m"),
            Some("https://updates.test/s"),
            Some("INVALID"),
            "macos",
            "x86_64",
            State::ConfigurationError,
        ),
    ] {
        let mut service = UpdateService::from_build_inputs(manifest, signature, key, os, arch);
        assert_eq!(service.state(), expected);
        assert!(!service.message().is_empty());
        assert!(!service.request());
        service.tick(Duration::from_secs(99999), 1500);
        assert_eq!(service.state(), expected);
    }
}

struct CancelSource(mpsc::Sender<()>);
impl CheckSource for CancelSource {
    fn check(&self, cancelled: &AtomicBool) -> Outcome {
        self.0.send(()).unwrap();
        while !cancelled.load(Ordering::Acquire) {
            std::thread::yield_now();
        }
        Err(Error::Transport(TransportError::Cancelled))
    }
}
struct PanicSource;
impl CheckSource for PanicSource {
    fn check(&self, _: &AtomicBool) -> Outcome {
        panic!("private backend text");
    }
}

#[test]
fn host_thread_start_failure_releases_admission_and_retries_on_schedule() {
    use rusty_jenkins_tray::release::service::CheckTask;
    fn fail(_: CheckTask) -> std::io::Result<std::thread::JoinHandle<Outcome>> {
        Err(std::io::Error::other("private host data"))
    }
    let mut service = UpdateService::with_spawner(Arc::new(PanicSource), fail);
    assert!(!service.request());
    assert_eq!(service.state(), State::Failed(Error::Worker));
    assert!(service.can_check());
    assert!(!service.message().contains("private"));
    service.tick(Duration::from_secs(3600), 1500);
    assert_eq!(service.state(), State::Failed(Error::Worker));
    assert!(service.is_finished());
}

#[test]
fn panic_is_redacted_and_drop_cancels_then_joins_owned_work() {
    let mut service = UpdateService::new(Arc::new(PanicSource));
    assert!(service.request());
    finish(&mut service, 1, 1500);
    assert_eq!(service.state(), State::Failed(Error::Worker));
    assert!(!service.message().contains("private"));
    assert!(!Error::Worker.to_string().contains("private"));
    let (tx, rx) = mpsc::channel();
    let mut service = UpdateService::new(Arc::new(CancelSource(tx)));
    assert!(service.request());
    rx.recv_timeout(Duration::from_secs(2)).unwrap();
    drop(service); // would hang if cancellation were not signalled before join
}

#[test]
fn each_supported_build_target_accepts_only_valid_complete_trust() {
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32])
        .verifying_key()
        .to_bytes();
    let key: String = key.iter().map(|b| format!("{b:02x}")).collect();
    for (os, arch) in [
        ("macos", "aarch64"),
        ("macos", "x86_64"),
        ("windows", "x86_64"),
    ] {
        let service = UpdateService::from_build_inputs(
            Some("https://updates.test/m"),
            Some("https://updates.test/s"),
            Some(&key),
            os,
            arch,
        );
        assert_eq!(service.state(), State::Idle);
        assert!(service.can_check());
    }
    for (manifest, signature) in [
        (None, Some("https://updates.test/s")),
        (Some("https://updates.test/m"), None),
        (
            Some("http://updates.test/m"),
            Some("https://updates.test/s"),
        ),
        (
            Some("https://updates.test/m"),
            Some("https://elsewhere.test/s"),
        ),
    ] {
        let service =
            UpdateService::from_build_inputs(manifest, signature, Some(&key), "windows", "x86_64");
        assert_eq!(service.state(), State::ConfigurationError);
    }
    for invalid in [
        "0".repeat(64),
        "FF".repeat(32),
        (0u8..=255)
            .find(|v| ed25519_dalek::VerifyingKey::from_bytes(&[*v; 32]).is_err())
            .map(|v| format!("{v:02x}").repeat(32))
            .unwrap(),
        "0".repeat(63),
        "g".repeat(64),
    ] {
        let service = UpdateService::from_build_inputs(
            Some("https://updates.test/m"),
            Some("https://updates.test/s"),
            Some(&invalid),
            "windows",
            "x86_64",
        );
        assert_eq!(service.state(), State::ConfigurationError);
    }
}

#[test]
fn background_https_adapter_authenticates_real_signed_responses_and_errors() {
    use rusty_jenkins_tray::release::{
        service::HttpsSource,
        transport::{Feed, NetworkOptions},
    };
    let (body, sig, key) = https::signed_metadata(b"archive", "https://updates.test/archive.zip");
    let server = https::Server::start(vec![https::ok(body), https::ok(sig)]);
    let feed = || Feed::new("https://updates.test/m", "https://updates.test/s", key).unwrap();
    let source = HttpsSource::with_options(
        feed(),
        Target::WindowsX64,
        "0.1.0".into(),
        server.options(),
        Arc::new(|| 1500),
    );
    let mut service = UpdateService::new(Arc::new(source));
    assert!(service.request());
    finish(&mut service, 1, 1500);
    assert_eq!(service.state(), State::Available);
    assert_eq!(server.finish().len(), 2);
    let source = HttpsSource::with_options(
        feed(),
        Target::WindowsX64,
        "0.1.0".into(),
        NetworkOptions {
            timeout: Duration::ZERO,
            ..Default::default()
        },
        Arc::new(|| 1500),
    );
    assert!(matches!(
        source.check(&AtomicBool::new(false)),
        Err(Error::Transport(TransportError::Configuration))
    ));
    let server = https::Server::start(vec![https::response(503, "", vec![])]);
    let source = HttpsSource::with_options(
        feed(),
        Target::WindowsX64,
        "0.1.0".into(),
        server.options(),
        Arc::new(|| 1500),
    );
    assert_eq!(
        source.check(&AtomicBool::new(false)).unwrap_err(),
        Error::Transport(TransportError::Http(503))
    );
    assert_eq!(server.finish().len(), 1);
}
