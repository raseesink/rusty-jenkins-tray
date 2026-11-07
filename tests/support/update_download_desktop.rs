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
    use ed25519_dalek::Signer;
    let now = release::service::unix_now();
    let mut doc: serde_json::Value =
        serde_json::from_str(include_str!("../../docs/release-manifest.example.json")).unwrap();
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
struct Offer;
impl CheckSource for Offer {
    fn check(&self, _: &AtomicBool) -> Result<Option<VerifiedRelease>, release::service::Error> {
        Ok(Some(offer()))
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
    desktop.updates = UpdateService::new(Arc::new(Offer));
    desktop.updates.set_automatic(false);
    assert!(desktop.updates.request());
    let deadline = Instant::now() + Duration::from_secs(3);
    while desktop.updates.state() != release::service::State::Available {
        desktop
            .updates
            .tick(Duration::ZERO, release::service::unix_now());
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    (desktop, monitor)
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
    let events: Vec<_> = ["Back", "Download verified archive"]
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
    wait_download(h.state_mut());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.state().downloads.state(), State::Idle);
}
