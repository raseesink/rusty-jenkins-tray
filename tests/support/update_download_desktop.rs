use super::*;
use rusty_jenkins_tray::release::{
    self, VerifiedRelease,
    download::{DownloadService, DownloadSource, Error, State},
    service::{CheckSource, UpdateService},
};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Instant,
};

fn offer() -> VerifiedRelease {
    versioned_offer("1.10.0")
}

fn versioned_offer(version: &str) -> VerifiedRelease {
    use ed25519_dalek::Signer;
    let now = release::service::unix_now();
    let mut doc: serde_json::Value =
        serde_json::from_str(include_str!("../../docs/release-manifest.example.json")).unwrap();
    doc["version"] = version.into();
    doc["published_unix_seconds"] = now.into();
    doc["expires_unix_seconds"] = (now + 3600).into();
    let bytes = serde_json::to_vec(&doc).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let sig = key
        .sign(&[release::SIGNING_PREFIX, &bytes].concat())
        .to_bytes();
    release::verify_release(
        &bytes,
        &sig,
        &key.verifying_key().to_bytes(),
        "0.1.0",
        release::Target::WindowsX64,
        now,
    )
    .unwrap()
    .unwrap()
}
struct Offer(VerifiedRelease);
impl CheckSource for Offer {
    fn check(&self, _: &AtomicBool) -> Result<Option<VerifiedRelease>, release::service::Error> {
        Ok(Some(self.0.clone()))
    }
}
struct Gate(
    mpsc::Sender<(PathBuf, String)>,
    Mutex<mpsc::Receiver<Result<(), Error>>>,
);
impl DownloadSource for Gate {
    fn download(
        &self,
        release: &VerifiedRelease,
        output: &Path,
        _: &AtomicBool,
    ) -> Result<(), Error> {
        self.0
            .send((output.into(), release.version().to_string()))
            .unwrap();
        self.1
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
    }
}
fn configured() -> (Desktop, Rc<RefCell<MonitorState>>) {
    let (mut desktop, monitor, _) = setup(config());
    desktop.updates = updated_offer(offer());
    (desktop, monitor)
}

fn updated_offer(release: VerifiedRelease) -> UpdateService {
    let mut updates = UpdateService::new(Arc::new(Offer(release)));
    updates.set_automatic(false);
    assert!(updates.request());
    let deadline = Instant::now() + Duration::from_secs(3);
    while updates.state() != release::service::State::Available {
        updates.tick(Duration::ZERO, release::service::unix_now());
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    updates
}
fn wait_download(desktop: &mut Desktop) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !desktop.downloads.is_finished() {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    desktop.tick(&egui::Context::default(), 1);
}

#[test]
fn explicit_keyboard_download_captures_destination_and_survives_navigation_offer_change_and_cancel_refresh()
 {
    let root = tempfile::tempdir().unwrap();
    for dark in [false, true] {
        let (mut desktop, monitor) = configured();
        desktop.dark = dark;
        let (started, seen) = mpsc::channel();
        let (result, pending) = mpsc::channel();
        desktop.downloads = DownloadService::new(Arc::new(Gate(started, Mutex::new(pending))));
        desktop.action(Action::About, &egui::Context::default());
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
        assert!(seen.try_recv().is_err());
        h.get_by_label("Archive destination").focus();
        h.run();
        let destination = root
            .path()
            .join(if dark { "dark.zip" } else { "light.zip" });
        h.event(egui::Event::Text(destination.display().to_string()));
        h.run();
        h.get_by_label("Download verified archive").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        let captured = seen.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(captured.0, destination);
        assert_eq!(captured.1, "1.10.0");
        assert_eq!(h.state().downloads.state(), State::Downloading);
        assert!(
            h.get_by_label("Download verified archive")
                .accesskit_node()
                .is_disabled()
        );
        h.state_mut().download_destination = root.path().join("edited.zip").display().to_string();
        h.state_mut().updates = UpdateService::default();
        h.state_mut()
            .action(Action::Cancel, &egui::Context::default());
        h.state_mut()
            .action(Action::Hide, &egui::Context::default());
        assert_eq!(monitor.borrow().cancels, 1);
        assert_eq!(h.state().downloads.state(), State::Downloading);
        assert_eq!(
            h.state().downloads.destination(),
            Some(destination.as_path())
        );
        h.state_mut()
            .action(Action::About, &egui::Context::default());
        h.run();
        assert!(h.query_by_label("Cancel download").is_some());
        assert!(
            h.query_by_label_contains("Downloading verified archive")
                .is_some()
        );
        assert!(
            !h.state()
                .support_report()
                .contains(destination.to_str().unwrap())
        );
        result.send(Ok(())).unwrap();
        wait_download(h.state_mut());
        h.run();
        assert!(
            h.query_by_label_contains("Verified archive saved")
                .is_some()
        );
        assert!(seen.try_recv().is_err());
    }
}

#[test]
fn no_offer_invalid_destination_cancellation_and_fixed_failure_feedback() {
    let (mut desktop, _, _) = setup(config());
    assert!(!desktop.request_download());
    let mut h = Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    h.get_by_label("About").click_accesskit();
    h.run();
    assert!(h.query_by_label("Download verified archive").is_none());
    let (mut desktop, _) = configured();
    assert!(!desktop.request_download());
    assert_eq!(desktop.downloads.state(), State::Failed(Error::Destination));
    let (started, seen) = mpsc::channel();
    let (result, pending) = mpsc::channel();
    desktop.downloads = DownloadService::new(Arc::new(Gate(started, Mutex::new(pending))));
    let root = tempfile::tempdir().unwrap();
    desktop.download_destination = root.path().join("chosen.zip").display().to_string();
    desktop.action(Action::About, &egui::Context::default());
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    h.get_by_label("Download verified archive")
        .click_accesskit();
    h.run();
    seen.recv_timeout(Duration::from_secs(2)).unwrap();
    h.get_by_label("Cancel download").click_accesskit();
    h.run();
    assert_eq!(h.state().downloads.state(), State::Cancelling);
    assert!(
        h.query_by_label_contains("Cancellation requested")
            .is_some()
    );
    result
        .send(Err(Error::Transport(
            release::transport::TransportError::Network,
        )))
        .unwrap();
    wait_download(h.state_mut());
    h.run();
    assert!(
        h.query_by_label_contains("Archive download failed")
            .is_some()
    );
    assert!(!h.state().support_report().contains("chosen.zip"));
}

struct QuitGate(mpsc::Sender<()>, Mutex<mpsc::Receiver<()>>);
impl DownloadSource for QuitGate {
    fn download(&self, _: &VerifiedRelease, _: &Path, cancelled: &AtomicBool) -> Result<(), Error> {
        self.0.send(()).unwrap();
        self.1
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        assert!(cancelled.load(Ordering::Acquire));
        Ok(())
    }
}
#[test]
fn quit_waits_for_owned_download_and_rejects_late_admission() {
    let (mut desktop, monitor) = configured();
    let root = tempfile::tempdir().unwrap();
    desktop.download_destination = root.path().join("chosen.zip").display().to_string();
    let (started, seen) = mpsc::channel();
    let (finish, gate) = mpsc::channel();
    desktop.downloads = DownloadService::new(Arc::new(QuitGate(started, Mutex::new(gate))));
    assert!(desktop.request_download());
    seen.recv_timeout(Duration::from_secs(2)).unwrap();
    let ctx = egui::Context::default();
    desktop.action(Action::Quit, &ctx);
    assert!(!desktop.request_download());
    monitor.borrow_mut().finished = true;
    desktop.tick(&ctx, 1);
    assert!(!desktop.closed);
    finish.send(()).unwrap();
    wait_download(&mut desktop);
    assert!(desktop.closed);
    assert_eq!(desktop.downloads.state(), State::Stopped);
}

#[test]
fn leaving_about_wins_over_same_frame_new_download() {
    use std::sync::atomic::AtomicUsize;
    struct Count(Arc<AtomicUsize>);
    impl DownloadSource for Count {
        fn download(&self, _: &VerifiedRelease, _: &Path, _: &AtomicBool) -> Result<(), Error> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }
    let (mut desktop, _) = configured();
    let root = tempfile::tempdir().unwrap();
    desktop.download_destination = root.path().join("chosen.zip").display().to_string();
    let calls = Arc::new(AtomicUsize::new(0));
    desktop.downloads = DownloadService::new(Arc::new(Count(calls.clone())));
    desktop.action(Action::About, &egui::Context::default());
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    click_in_one_frame(&mut h, ["Back", "Download verified archive"]);
    wait_download(h.state_mut());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.state().downloads.state(), State::Idle);
}

fn click_in_one_frame(h: &mut Harness<'_, Desktop>, labels: [&str; 2]) {
    let events: Vec<_> = labels
        .into_iter()
        .map(|name| {
            let (target_node, target_tree) = h.get_by_label(name).accesskit_node().locate();
            egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                target_node,
                target_tree,
                action: egui::accesskit::Action::Click,
                data: None,
            })
        })
        .collect();
    h.input_mut().events.extend(events);
    h.step();
    h.run();
}

type PackageResult = Result<release::package::PackageSummary, release::package::InspectionError>;
struct InspectionGate {
    entered: mpsc::Sender<(PathBuf, semver::Version)>,
    release: Mutex<mpsc::Receiver<PackageResult>>,
    cancelled: mpsc::Sender<bool>,
}
impl DownloadSource for InspectionGate {
    fn download(&self, _: &VerifiedRelease, _: &Path, _: &AtomicBool) -> Result<(), Error> {
        Ok(())
    }
    fn inspect_saved(
        &self,
        release: &VerifiedRelease,
        path: &Path,
        cancelled: &AtomicBool,
    ) -> PackageResult {
        self.entered
            .send((path.into(), release.version().clone()))
            .unwrap();
        let result = self
            .release
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        self.cancelled
            .send(cancelled.load(Ordering::Acquire))
            .unwrap();
        result
    }
}

#[test]
fn saved_package_inspection_survives_offer_changes_and_owns_cancel_and_quit() {
    use release::download::InspectionState;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("saved.zip");
    let (mut desktop, monitor) = configured();
    let (entered, seen) = mpsc::channel();
    let (release, pending) = mpsc::channel();
    let (cancelled, observed_cancel) = mpsc::channel();
    desktop.downloads = DownloadService::new(Arc::new(InspectionGate {
        entered,
        release: Mutex::new(pending),
        cancelled,
    }));
    assert!(desktop.downloads.request(&offer(), path.clone()));
    wait_download(&mut desktop);
    desktop.updates = UpdateService::default();
    desktop.download_destination = root.path().join("draft.zip").display().to_string();
    desktop.action(Action::About, &egui::Context::default());
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);

    h.get_by_label("Inspect saved package").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    let (captured, version) = seen.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(captured, path);
    assert_eq!(version.to_string(), "1.10.0");
    assert!(!h.state().downloads.can_start());
    h.get_by_label("Cancel inspection").click_accesskit();
    h.run();
    assert_eq!(
        h.state().downloads.inspection(),
        &InspectionState::Cancelling
    );
    assert!(
        h.query_by_label_contains("Waiting for package inspection")
            .is_some()
    );
    release
        .send(Err(release::package::InspectionError::Artifact(
            release::artifact::ArtifactError::Cancelled,
        )))
        .unwrap();
    wait_download(h.state_mut());
    h.run();
    assert!(
        observed_cancel
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
    );
    assert!(
        h.query_by_label_contains("Package inspection failed.")
            .is_some()
    );
    assert_eq!(h.state().downloads.state(), State::Saved);

    h.state_mut().updates = updated_offer(versioned_offer("1.11.0"));
    h.run();
    assert!(h.query_by_label_contains("1.11.0").is_some());
    for (target, label) in [
        (release::Target::WindowsX64, "Windows x64"),
        (release::Target::MacArm64, "macOS (Apple silicon)"),
        (release::Target::MacX64, "macOS (Intel)"),
    ] {
        h.get_by_label("Inspect saved package").click_accesskit();
        h.run();
        assert_eq!(
            seen.recv_timeout(Duration::from_secs(2)).unwrap(),
            (path.clone(), version.clone())
        );
        h.state_mut()
            .action(Action::Cancel, &egui::Context::default());
        h.state_mut()
            .action(Action::Hide, &egui::Context::default());
        release
            .send(Ok(release::package::PackageSummary {
                version: version.clone(),
                target,
                entries: 3,
                expanded_bytes: 1024,
            }))
            .unwrap();
        wait_download(h.state_mut());
        assert!(
            !observed_cancel
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
        );
        h.state_mut()
            .action(Action::About, &egui::Context::default());
        h.run();
        assert!(h.query_by_label_contains(label).is_some());
    }
    click_in_one_frame(&mut h, ["Back", "Inspect saved package"]);
    assert!(seen.try_recv().is_err());
    h.state_mut()
        .action(Action::About, &egui::Context::default());
    h.run();
    h.get_by_label("Inspect saved package").click_accesskit();
    h.run();
    assert_eq!(seen.recv_timeout(Duration::from_secs(2)).unwrap().0, path);
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    monitor.borrow_mut().finished = true;
    h.state_mut().tick(&egui::Context::default(), 1);
    assert!(!h.state().closed);
    assert!(!h.state_mut().downloads.inspect());
    h.state_mut().downloads.cancel();
    release
        .send(Err(release::package::InspectionError::Io))
        .unwrap();
    wait_download(h.state_mut());
    assert!(
        observed_cancel
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
    );
    assert!(h.state().closed);
    assert_eq!(h.state().downloads.inspection(), &InspectionState::Idle);
}

struct PublisherGate(InspectionGate);
impl DownloadSource for PublisherGate {
    fn download(
        &self,
        release: &VerifiedRelease,
        path: &Path,
        cancelled: &AtomicBool,
    ) -> Result<(), Error> {
        self.0.download(release, path, cancelled)
    }

    fn check_saved_publisher(
        &self,
        release: &VerifiedRelease,
        path: &Path,
        _: &release::publisher::PublisherPolicy,
        cancelled: &AtomicBool,
    ) -> Result<release::package::PackageSummary, release::download::InspectionFailure> {
        self.0
            .inspect_saved(release, path, cancelled)
            .map_err(release::download::InspectionFailure::Package)
    }
}

#[test]
fn saved_publisher_check_is_explicit_cancellable_and_uses_the_captured_archive() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("saved.zip");
    let (mut desktop, monitor) = configured();
    let (entered, seen) = mpsc::channel();
    let (release, pending) = mpsc::channel();
    let (cancelled, observed_cancel) = mpsc::channel();
    desktop.downloads = DownloadService::new(Arc::new(PublisherGate(InspectionGate {
        entered,
        release: Mutex::new(pending),
        cancelled,
    })));
    assert!(desktop.downloads.request(&offer(), path.clone()));
    wait_download(&mut desktop);
    desktop.action(Action::About, &egui::Context::default());
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);

    assert!(h.query_by_label("Check saved publisher").is_none());
    assert!(
        h.query_by_label_contains("Publisher trust is unconfigured")
            .is_some()
    );
    let downloads = std::mem::take(&mut h.state_mut().downloads);
    h.state_mut().downloads = downloads
        .with_publisher_policy(release::publisher::PublisherPolicy::windows(&"00".repeat(32)).ok());
    h.state_mut().updates = updated_offer(versioned_offer("1.11.0"));
    let different = root.path().join("different.zip");
    h.state_mut().download_destination = different.display().to_string();
    h.run();
    assert!(seen.try_recv().is_err());
    click_in_one_frame(&mut h, ["Back", "Check saved publisher"]);
    assert!(seen.try_recv().is_err());
    h.state_mut()
        .action(Action::About, &egui::Context::default());
    h.run();
    h.get_by_label("Check saved publisher").click_accesskit();
    h.run();
    let (captured, version) = seen.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(captured, path);
    assert_eq!(version.to_string(), "1.10.0");
    assert!(!h.state().downloads.can_start());
    assert!(h.query_by_label("Checking saved publisher…").is_some());
    release
        .send(Err(release::package::InspectionError::Io))
        .unwrap();
    wait_download(h.state_mut());
    h.run();
    assert!(
        !observed_cancel
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
    );
    assert!(
        h.query_by_label_contains("Publisher check failed.")
            .is_some()
    );

    h.get_by_label("Check saved publisher").click_accesskit();
    h.run();
    assert_eq!(seen.recv_timeout(Duration::from_secs(2)).unwrap().0, path);
    h.state_mut()
        .action(Action::Cancel, &egui::Context::default());
    h.state_mut()
        .action(Action::Hide, &egui::Context::default());
    release
        .send(Ok(release::package::PackageSummary {
            version,
            target: release::Target::WindowsX64,
            entries: 3,
            expanded_bytes: 1024,
        }))
        .unwrap();
    wait_download(h.state_mut());
    assert!(
        !observed_cancel
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
    );
    h.state_mut()
        .action(Action::About, &egui::Context::default());
    h.run();
    assert!(
        h.query_by_label("Publisher matched the pinned identity at check time.")
            .is_some()
    );
    assert!(h.state_mut().request_download());
    wait_download(h.state_mut());
    h.run();
    assert!(h.query_by_label_contains("Publisher matched").is_none());
    assert!(!h.state().downloads.publisher_inspection());

    h.get_by_label("Check saved publisher").click_accesskit();
    h.run();
    let (captured, version) = seen.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(captured, different);
    assert_eq!(version.to_string(), "1.11.0");
    h.get_by_label("Cancel publisher check").click_accesskit();
    h.run();
    assert!(
        h.query_by_label_contains("Waiting for publisher verification")
            .is_some()
    );
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    monitor.borrow_mut().finished = true;
    h.state_mut().tick(&egui::Context::default(), 1);
    assert!(!h.state().closed);
    release
        .send(Err(release::package::InspectionError::Io))
        .unwrap();
    wait_download(h.state_mut());
    assert!(
        observed_cancel
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
    );
    assert!(h.state().closed);
    assert_eq!(
        h.state().downloads.inspection(),
        &release::download::InspectionState::Idle
    );
}
