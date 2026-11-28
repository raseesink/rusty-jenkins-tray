#[path = "support/update_https.rs"]
mod https;
#[allow(dead_code)]
#[path = "support/package_fixture.rs"]
mod package_fixture;
use rusty_jenkins_tray::release::{
    Target, VerifiedRelease,
    download::{
        DownloadService, DownloadSource, DownloadTask, Error, HttpsDownload, InspectionFailure,
        InspectionSpawner, InspectionState, InspectionTask, State,
    },
    package::{InspectionError, PackageSummary},
    transport::{NetworkOptions, TransportError},
    verify_release,
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

fn release() -> VerifiedRelease {
    let (body, sig, key) = https::signed_metadata(b"archive", "https://updates.test/archive.zip");
    verify_release(
        &body,
        sig.as_slice().try_into().unwrap(),
        &key,
        "0.1.0",
        Target::WindowsX64,
        1500,
    )
    .unwrap()
    .unwrap()
}
fn finish(service: &mut DownloadService) {
    let deadline = Instant::now() + Duration::from_secs(4);
    while !service.is_finished() {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    service.poll();
}
type Observed = (String, PathBuf, thread::ThreadId);
struct Gate {
    started: mpsc::Sender<Observed>,
    result: Mutex<mpsc::Receiver<Result<(), Error>>>,
}
impl DownloadSource for Gate {
    fn download(
        &self,
        release: &VerifiedRelease,
        output: &Path,
        _: &AtomicBool,
    ) -> Result<(), Error> {
        self.started
            .send((
                release.version().to_string(),
                output.into(),
                thread::current().id(),
            ))
            .unwrap();
        self.result
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
    }
}
#[test]
fn captures_one_worker_and_preserves_success_after_late_cancel() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("chosen.zip");
    let (seen, observed) = mpsc::channel();
    let (result, pending) = mpsc::channel();
    let mut service = DownloadService::new(Arc::new(Gate {
        started: seen,
        result: Mutex::new(pending),
    }));
    assert_eq!(service.state(), State::Idle);
    assert!(service.can_start());
    service.cancel();
    service.poll();
    assert!(service.request(&release(), output.clone()));
    assert!(!service.request(&release(), root.path().join("other.zip")));
    let capture = observed.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(capture.0, "1.0.0");
    assert_eq!(capture.1, output);
    assert_ne!(capture.2, thread::current().id());
    assert_eq!(service.version().unwrap().to_string(), "1.0.0");
    assert_eq!(service.destination(), Some(output.as_path()));
    assert_eq!(service.state(), State::Downloading);
    assert!(!service.is_finished());
    service.poll();
    service.cancel();
    service.cancel();
    assert_eq!(service.state(), State::Cancelling);
    assert!(!service.can_start());
    // A source can finish publication just before it observes cancellation.
    result.send(Ok(())).unwrap();
    finish(&mut service);
    assert_eq!(service.state(), State::Saved);
    assert!(service.can_start());
    service.cancel();
    assert_eq!(service.state(), State::Saved);
    service.stop();
    assert!(!service.request(&release(), output));
    assert_eq!(service.state(), State::Stopped);
}

struct CancelSource(mpsc::Sender<()>);
impl DownloadSource for CancelSource {
    fn download(&self, _: &VerifiedRelease, _: &Path, cancelled: &AtomicBool) -> Result<(), Error> {
        self.0.send(()).unwrap();
        while !cancelled.load(Ordering::Acquire) {
            thread::yield_now();
        }
        Err(Error::Transport(TransportError::Cancelled))
    }
}
struct PanicSource;
impl DownloadSource for PanicSource {
    fn download(&self, _: &VerifiedRelease, _: &Path, _: &AtomicBool) -> Result<(), Error> {
        panic!("private source data");
    }
}
#[test]
fn invalid_destinations_start_failures_panics_and_drop_are_honest() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("chosen.zip");
    fn fail(_: DownloadTask) -> std::io::Result<thread::JoinHandle<Result<(), Error>>> {
        Err(std::io::Error::other("private host error"))
    }
    let mut service = DownloadService::with_spawner(Arc::new(PanicSource), fail);
    for path in [
        PathBuf::new(),
        "relative.zip".into(),
        root.path().join("bad.txt"),
        root.path().join("bad\0.zip"),
        root.path().join(format!("{}.zip", "a".repeat(4096))),
    ] {
        assert!(!service.request(&release(), path));
        assert_eq!(service.state(), State::Failed(Error::Destination));
    }
    assert!(!service.request(&release(), output.clone()));
    assert_eq!(service.state(), State::Failed(Error::Worker));
    assert!(service.can_start());
    let mut service = DownloadService::new(Arc::new(PanicSource));
    assert!(service.request(&release(), output.clone()));
    finish(&mut service);
    assert_eq!(service.state(), State::Failed(Error::Worker));
    for error in [
        Error::Destination,
        Error::Worker,
        Error::Transport(TransportError::Network),
    ] {
        assert!(!error.to_string().is_empty());
        assert!(!error.to_string().contains("private"));
    }
    let (started, seen) = mpsc::channel();
    let mut service = DownloadService::new(Arc::new(CancelSource(started)));
    assert!(service.request(&release(), output.clone()));
    seen.recv_timeout(Duration::from_secs(2)).unwrap();
    service.cancel();
    finish(&mut service);
    assert_eq!(
        service.state(),
        State::Failed(Error::Transport(TransportError::Cancelled))
    );
    // The next admitted transfer must receive a fresh cancellation token.
    assert!(service.request(&release(), output));
    seen.recv_timeout(Duration::from_secs(2)).unwrap();
    drop(service); // signals cancellation before joining
}

#[test]
fn stop_suppresses_late_success_and_join_reaps_the_worker() {
    let root = tempfile::tempdir().unwrap();
    let (started, seen) = mpsc::channel();
    let (result, pending) = mpsc::channel();
    let mut service = DownloadService::new(Arc::new(Gate {
        started,
        result: Mutex::new(pending),
    }));
    assert!(service.request(&release(), root.path().join("chosen.zip")));
    seen.recv_timeout(Duration::from_secs(2)).unwrap();
    service.stop();
    result.send(Ok(())).unwrap();
    finish(&mut service);
    service.join();
    assert_eq!(service.state(), State::Stopped);
}

#[test]
fn real_background_https_publishes_only_matching_bytes_and_preserves_existing_output() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("chosen.zip");
    let server = https::Server::start(vec![
        https::ok(b"archive".to_vec()),
        https::ok(b"archive".to_vec()),
        https::ok(b"corrupt".to_vec()),
    ]);
    let source = HttpsDownload::with_options(server.options(), Arc::new(|| 1500));
    let mut service = DownloadService::new(Arc::new(source));
    assert!(service.request(&release(), output.clone()));
    finish(&mut service);
    assert_eq!(service.state(), State::Saved);
    assert_eq!(std::fs::read(&output).unwrap(), b"archive");
    assert!(service.inspect());
    finish(&mut service);
    assert_eq!(
        service.inspection(),
        &InspectionState::Failed(InspectionFailure::Package(InspectionError::Artifact(
            rusty_jenkins_tray::release::artifact::ArtifactError::Freshness,
        ))),
    );
    std::fs::rename(&output, root.path().join("parked.zip")).unwrap();
    assert!(service.inspect());
    finish(&mut service);
    assert_eq!(
        service.inspection(),
        &InspectionState::Failed(InspectionFailure::Package(InspectionError::Io))
    );
    std::fs::rename(root.path().join("parked.zip"), &output).unwrap();
    assert!(service.request(&release(), output.clone()));
    finish(&mut service);
    assert_eq!(
        service.state(),
        State::Failed(Error::Transport(TransportError::Artifact(
            rusty_jenkins_tray::release::artifact::ArtifactError::Exists
        )))
    );
    let corrupt = root.path().join("corrupt.zip");
    assert!(service.request(&release(), corrupt.clone()));
    finish(&mut service);
    assert!(matches!(service.state(), State::Failed(_)));
    assert!(!corrupt.exists());
    assert_eq!(std::fs::read(output).unwrap(), b"archive");
    assert_eq!(server.finish().len(), 3);
    let source = HttpsDownload::with_options(
        NetworkOptions {
            timeout: Duration::ZERO,
            ..Default::default()
        },
        Arc::new(|| 1500),
    );
    assert_eq!(
        source.download(&release(), &corrupt, &AtomicBool::new(false)),
        Err(Error::Transport(TransportError::Configuration))
    );
    let source = HttpsDownload::with_options(NetworkOptions::default(), Arc::new(|| 2001));
    assert!(matches!(
        source.download(&release(), &corrupt, &AtomicBool::new(false)),
        Err(Error::Transport(TransportError::Artifact(_)))
    ));
    let _ = DownloadService::default();
}

struct SavedBytes(Vec<u8>);
impl DownloadSource for SavedBytes {
    fn download(&self, _: &VerifiedRelease, path: &Path, _: &AtomicBool) -> Result<(), Error> {
        std::fs::write(path, &self.0).unwrap();
        Ok(())
    }
}

#[test]
fn offline_inspection_checks_the_exact_saved_archive_and_is_retryable() {
    let bytes = package_fixture::zip(&package_fixture::windows());
    let captured = package_fixture::signed_at(
        &bytes,
        Target::WindowsX64,
        rusty_jenkins_tray::release::service::unix_now(),
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("verified.zip");
    let mut service = DownloadService::new(Arc::new(SavedBytes(bytes.clone())));
    assert!(!service.inspect());
    assert!(service.request(&captured, path.clone()));
    finish(&mut service);
    assert!(service.inspect());
    assert!(!service.request(&release(), directory.path().join("other.zip")));
    finish(&mut service);
    match service.inspection() {
        InspectionState::Passed(summary) => {
            assert_eq!(summary.version.to_string(), "1.0.0");
            assert_eq!(summary.target, Target::WindowsX64);
            assert_eq!(summary.entries, 3);
        }
        other => panic!("unexpected package result: {other:?}"),
    }
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    let mut altered = bytes.clone();
    altered[60] ^= 1;
    std::fs::write(&path, &altered).unwrap();
    assert!(service.inspect());
    finish(&mut service);
    assert_eq!(
        service.inspection(),
        &InspectionState::Failed(InspectionFailure::Package(
            rusty_jenkins_tray::release::package::InspectionError::Artifact(
                rusty_jenkins_tray::release::artifact::ArtifactError::Digest,
            ),
        )),
    );
    assert_eq!(service.state(), State::Saved);
    assert_eq!(std::fs::read(&path).unwrap(), altered);
}

#[test]
fn inspection_rejects_unavailable_and_nonregular_paths_and_resets_on_new_download() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("verified.zip");
    let mut service = DownloadService::new(Arc::new(SavedBytes(b"archive".to_vec())));
    assert!(service.request(&release(), path.clone()));
    finish(&mut service);
    assert!(service.inspect());
    finish(&mut service);
    assert_eq!(
        service.inspection(),
        &InspectionState::Failed(InspectionFailure::Package(InspectionError::Artifact(
            rusty_jenkins_tray::release::artifact::ArtifactError::Freshness,
        ))),
    );

    std::fs::remove_file(&path).unwrap();
    for directory in [false, true] {
        if directory {
            std::fs::create_dir(&path).unwrap();
        }
        assert!(service.inspect());
        finish(&mut service);
        assert_eq!(
            service.inspection(),
            &InspectionState::Failed(InspectionFailure::Package(InspectionError::Io))
        );
    }
    #[cfg(target_os = "macos")]
    {
        std::fs::remove_dir(&path).unwrap();
        let other = directory.path().join("other.zip");
        std::fs::write(&other, b"archive").unwrap();
        std::os::unix::fs::symlink(&other, &path).unwrap();
        assert!(service.inspect());
        finish(&mut service);
        assert_eq!(
            service.inspection(),
            &InspectionState::Failed(InspectionFailure::Package(InspectionError::Io))
        );
        assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
        std::fs::remove_file(&path).unwrap();
        assert!(
            std::process::Command::new("/usr/bin/mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        assert!(service.inspect());
        finish(&mut service);
        assert_eq!(
            service.inspection(),
            &InspectionState::Failed(InspectionFailure::Package(InspectionError::Io))
        );
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, b"archive").unwrap();
        let exclusive = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert!(service.inspect());
        finish(&mut service);
        assert_eq!(
            service.inspection(),
            &InspectionState::Failed(InspectionFailure::Package(InspectionError::Io))
        );
        drop(exclusive);
    }
    assert!(service.request(&release(), directory.path().join("new.zip")));
    assert_eq!(service.inspection(), &InspectionState::Idle);
    finish(&mut service);
    assert_eq!(service.state(), State::Saved);
}

struct PanicDuringInspection;
impl DownloadSource for PanicDuringInspection {
    fn download(&self, _: &VerifiedRelease, path: &Path, _: &AtomicBool) -> Result<(), Error> {
        std::fs::write(path, b"archive").unwrap();
        Ok(())
    }

    fn inspect_saved(
        &self,
        _: &VerifiedRelease,
        _: &Path,
        _: &AtomicBool,
    ) -> Result<PackageSummary, InspectionError> {
        panic!("private fixture path");
    }
}

#[test]
fn inspection_spawn_and_worker_failures_preserve_the_saved_capture() {
    let directory = tempfile::tempdir().unwrap();
    let refused: InspectionSpawner = |_| Err(std::io::Error::other("private fixture failure"));
    let admitted: InspectionSpawner = |task: InspectionTask| thread::Builder::new().spawn(task);
    for (spawn, starts) in [(refused, false), (admitted, true)] {
        let path = directory.path().join(format!("saved-{starts}.zip"));
        let mut service = DownloadService::with_spawners(
            Arc::new(PanicDuringInspection),
            |task| thread::Builder::new().spawn(task),
            spawn,
        );
        assert!(service.request(&release(), path.clone()));
        finish(&mut service);
        assert_eq!(service.inspect(), starts);
        finish(&mut service);
        assert_eq!(
            service.inspection(),
            &InspectionState::Failed(InspectionFailure::Worker)
        );
        assert!(service.can_inspect());
        assert_eq!(service.state(), State::Saved);
        assert_eq!(service.destination(), Some(path.as_path()));
        assert_eq!(std::fs::read(&path).unwrap(), b"archive");
    }
    assert_eq!(
        InspectionFailure::Worker.to_string(),
        "The package inspection worker could not complete."
    );
}

#[test]
fn publisher_pins_are_independent_and_selected_for_the_build_os() {
    use rusty_jenkins_tray::release::publisher::PublisherPolicy;
    let certificate = "a1".repeat(32);
    for (os, apple, windows, expected) in [
        ("macos", Some("ABCD123456"), None, true),
        ("macos", None, Some(certificate.as_str()), false),
        ("macos", Some("bad"), Some(certificate.as_str()), false),
        ("windows", None, Some(certificate.as_str()), true),
        ("windows", Some("ABCD123456"), None, false),
        ("windows", Some("ABCD123456"), Some("bad"), false),
        (
            "linux",
            Some("ABCD123456"),
            Some(certificate.as_str()),
            false,
        ),
    ] {
        assert_eq!(
            PublisherPolicy::from_build_inputs(os, apple, windows).is_some(),
            expected
        );
    }
}

#[test]
fn configured_saved_check_rejects_tampering_and_unsigned_package() {
    use rusty_jenkins_tray::release::{
        publisher::{PublisherError, PublisherPolicy},
        service::unix_now,
    };
    let (target, entries, policy) = if cfg!(target_os = "macos") {
        (
            Target::MacArm64,
            package_fixture::mac(),
            PublisherPolicy::macos("ABCD123456"),
        )
    } else {
        (
            Target::WindowsX64,
            package_fixture::windows(),
            PublisherPolicy::windows(&"ab".repeat(32)),
        )
    };
    let bytes = package_fixture::zip(&entries);
    let captured = package_fixture::signed_at(&bytes, target, unix_now());
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("saved.zip");
    let mut service = DownloadService::new(Arc::new(SavedBytes(bytes.clone())));
    assert!(service.request(&captured, path.clone()));
    finish(&mut service);
    assert!(!service.can_check_publisher());
    assert!(!service.check_publisher());

    let mut service = service.with_publisher_policy(Some(policy.unwrap()));
    assert!(service.can_check_publisher());
    std::fs::write(&path, b"replaced").unwrap();
    assert!(service.check_publisher());
    assert!(!service.inspect());
    finish(&mut service);
    assert!(matches!(
        service.inspection(),
        InspectionState::Failed(InspectionFailure::Package(_))
    ));
    assert_eq!(std::fs::read(&path).unwrap(), b"replaced");

    std::fs::remove_file(&path).unwrap();
    assert!(service.check_publisher());
    finish(&mut service);
    assert_eq!(
        service.inspection(),
        &InspectionState::Failed(InspectionFailure::Package(InspectionError::Io))
    );

    std::fs::write(&path, &bytes).unwrap();
    assert!(service.check_publisher());
    finish(&mut service);
    let error = InspectionFailure::Publisher(PublisherError::Untrusted);
    assert_eq!(service.inspection(), &InspectionState::Failed(error));
    assert_eq!(error.to_string(), PublisherError::Untrusted.to_string());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(service.state(), State::Saved);
    let expired = package_fixture::signed(&bytes, target);
    let expired_path = directory.path().join("expired.zip");
    assert!(service.request(&expired, expired_path.clone()));
    finish(&mut service);
    assert_eq!(service.inspection(), &InspectionState::Idle);
    assert!(!service.publisher_inspection());
    assert!(service.check_publisher());
    finish(&mut service);
    assert_eq!(
        service.inspection(),
        &InspectionState::Failed(InspectionFailure::Package(InspectionError::Artifact(
            rusty_jenkins_tray::release::artifact::ArtifactError::Freshness
        )))
    );
    assert_eq!(std::fs::read(&expired_path).unwrap(), bytes);
}
