use super::tray_navigation::click_together;
use super::*;
use rusty_jenkins_tray::release::{
    self, VerifiedRelease,
    service::{CheckSource, Error, State, UpdateService},
    transport::TransportError,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
};

const MANUAL: &str = "Check for updates";
const CHECKING: &str = "Checking for updates…";

type Outcome = Result<Option<VerifiedRelease>, Error>;

struct Checks {
    calls: Arc<AtomicUsize>,
    outcomes: Mutex<mpsc::Receiver<Outcome>>,
}

impl CheckSource for Checks {
    fn check(&self, _: &AtomicBool) -> Outcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.outcomes
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
    }
}

fn configured_updates() -> (UpdateService, Arc<AtomicUsize>, mpsc::Sender<Outcome>) {
    let (send, receive) = mpsc::channel();
    let calls = Arc::new(AtomicUsize::new(0));
    let updates = UpdateService::new(Arc::new(Checks {
        calls: calls.clone(),
        outcomes: Mutex::new(receive),
    }));
    (updates, calls, send)
}

fn minimum_monitor(desktop: Desktop) -> Harness<'static, Desktop> {
    Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop)
}

fn activate(harness: &mut Harness<'_, Desktop>, label: &str) {
    let control = harness.get_by_label(label);
    assert!(harness.ctx.content_rect().contains_rect(control.rect()));
    assert!(!control.accesskit_node().is_disabled());
    control.focus();
    harness.run();
    assert!(harness.get_by_label(label).is_focused());
    harness.key_press(egui::Key::Enter);
    harness.run();
}

fn assert_update_in_view(harness: &Harness<'_, Desktop>, message: &str) {
    let window = harness.ctx.content_rect();
    let back = harness.get_by_label("Back").rect();
    for label in ["Application updates", message] {
        let rect = harness.get_by_label(label).rect();
        assert!(
            window.contains_rect(rect),
            "{label} is outside the window: {rect:?}"
        );
        assert!(
            rect.top() >= back.bottom(),
            "{label} is behind Back: {rect:?}"
        );
    }
}

fn complete(harness: &mut Harness<'_, Desktop>, now: u64) {
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while harness.state().updates.state() == State::Checking {
        harness.state_mut().updates.tick(Duration::ZERO, now);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    harness.run();
}

#[test]
fn manual_check_reveals_pending_status_at_minimum_size_in_both_layouts() {
    for compact in [false, true] {
        for dark in [false, true] {
            let mut config = config();
            config.set_compact_monitor(compact);
            config.set_automatic_update_checks(false);
            let (mut desktop, monitor, _) = setup(config);
            desktop.dark = dark;
            let (mut updates, calls, send) = configured_updates();
            updates.set_automatic(false);
            desktop.updates = updates;
            monitor.borrow_mut().updates.push(update(0));
            let mut harness = minimum_monitor(desktop);
            let ctx = harness.ctx.clone();
            harness.state_mut().tick(&ctx, 0);
            harness.run();
            assert_eq!(harness.state().updates.state(), State::Idle);
            assert!(harness.query_by_label("Platform / API").is_some());
            assert_eq!(harness.query_by_label("Open project").is_none(), compact);
            activate(&mut harness, MANUAL);
            assert_update_in_view(&harness, CHECKING);

            harness.get_by_label("Back").click_accesskit();
            harness.run();
            assert!(harness.get_by_label(MANUAL).accesskit_node().is_disabled());
            harness.get_by_label(MANUAL).click_accesskit();
            harness.run();
            assert!(harness.query_by_label("Search jobs").is_some());
            activate(&mut harness, CHECKING);
            assert_update_in_view(&harness, CHECKING);

            send.send(Ok(None)).unwrap();
            complete(&mut harness, release::service::unix_now());
            assert_update_in_view(&harness, "Last check: no newer compatible release found.");
            harness.get_by_label("Back").click_accesskit();
            harness.run();
            assert!(
                harness
                    .query_by_label("No newer compatible release")
                    .is_some()
            );
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert_eq!(monitor.borrow().refreshes, 0);
            assert!(!harness.state().updates.automatic());
        }
    }
}

#[test]
fn ordinary_about_keeps_its_view_after_opening_update_details() {
    let (desktop, _, _) = setup(config());
    let mut harness = minimum_monitor(desktop);
    let title = "Rusty Jenkins Tray";
    let message = "Update checks are not configured for this build.";
    activate(&mut harness, "About");
    let ordinary_title = harness.get_by_label(title).rect();
    assert!(ordinary_title.top() >= harness.get_by_label("Back").rect().bottom());
    activate(&mut harness, "Back");

    activate(&mut harness, "Updates unconfigured");
    assert_update_in_view(&harness, message);
    activate(&mut harness, "Back");
    activate(&mut harness, "About");
    assert_eq!(harness.get_by_label(title).rect(), ordinary_title);
}

#[test]
fn update_details_puts_check_retry_in_tab_order_before_other_about_actions() {
    let (mut desktop, _, _) = setup(config());
    let (mut updates, calls, send) = configured_updates();
    assert!(updates.request());
    send.send(Ok(None)).unwrap();
    desktop.updates = updates;
    let mut harness = minimum_monitor(desktop);
    complete(&mut harness, release::service::unix_now());
    harness.get_by_label(MANUAL).focus();
    harness.run();
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(
        harness
            .get_by_label("No newer compatible release")
            .is_focused()
    );
    harness.key_press(egui::Key::Enter);
    harness.run();

    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Back").is_focused());
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(harness.get_by_label(MANUAL).is_focused());
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(harness.state().updates.state(), State::Checking);
    send.send(Ok(None)).unwrap();
    complete(&mut harness, release::service::unix_now());
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    harness
        .get_by_label("Font license (Source Sans 3)")
        .scroll_to_me();
    harness.run();
    activate(&mut harness, "Back");
    activate(&mut harness, "No newer compatible release");
    assert_update_in_view(&harness, "Last check: no newer compatible release found.");
}

#[test]
fn monitor_explains_unavailable_checks_and_opens_details_without_work() {
    for (updates, label, message) in [
        (
            UpdateService::default(),
            "Updates unconfigured",
            "Update checks are not configured for this build.",
        ),
        (
            UpdateService::from_build_inputs(Some("invalid"), None, None, "macos", "aarch64"),
            "Update configuration invalid",
            "Update publisher configuration is invalid or unsupported.",
        ),
    ] {
        let (mut desktop, _, _) = setup(config());
        desktop.updates = updates;
        let original = desktop.updates.state();
        let mut harness = minimum_monitor(desktop);
        assert!(harness.get_by_label(MANUAL).accesskit_node().is_disabled());
        activate(&mut harness, label);
        assert_update_in_view(&harness, message);
        assert_eq!(harness.state().updates.state(), original);
    }
}

#[test]
fn monitor_status_preserves_an_automatic_outcome_over_a_same_frame_check() {
    use ed25519_dalek::Signer;
    let now = release::service::unix_now();
    let mut document: serde_json::Value =
        serde_json::from_str(include_str!("../../docs/release-manifest.example.json")).unwrap();
    document["published_unix_seconds"] = now.into();
    document["expires_unix_seconds"] = (now + 3600).into();
    let bytes = serde_json::to_vec(&document).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let signature = key
        .sign(&[release::SIGNING_PREFIX, bytes.as_slice()].concat())
        .to_bytes();
    let offer = release::verify_release(
        &bytes,
        &signature,
        &key.verifying_key().to_bytes(),
        "0.1.0",
        release::Target::WindowsX64,
        now,
    )
    .unwrap()
    .unwrap();
    let message = format!("Update available: {}.", offer.version());
    let (mut desktop, _, _) = setup(config());
    let (mut updates, calls, send) = configured_updates();
    updates.tick(Duration::ZERO, now);
    send.send(Ok(Some(offer))).unwrap();
    desktop.updates = updates;
    let mut harness = minimum_monitor(desktop);
    complete(&mut harness, now);

    click_together(&mut harness, &[MANUAL, "Update available"]);
    harness.run();
    assert_update_in_view(&harness, &message);
    assert_eq!(harness.state().updates.state(), State::Available);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        harness.state().downloads.state(),
        release::download::State::Idle
    );
}

#[test]
fn monitor_update_navigation_respects_other_same_frame_actions() {
    use rusty_jenkins_tray::desktop::settings::ControllerSettings;
    for destination in ["Settings", "About", "Hide to tray", "Quit"] {
        let (mut desktop, _, _) = setup(config());
        let directory = tempfile::tempdir().unwrap();
        desktop.settings =
            Some(ControllerSettings::open(&directory.path().join("settings.json")).unwrap());
        let (mut updates, calls, send) = configured_updates();
        assert!(updates.request());
        send.send(Err(Error::Transport(TransportError::Network)))
            .unwrap();
        desktop.updates = updates;
        let mut harness = minimum_monitor(desktop);
        complete(&mut harness, release::service::unix_now());
        click_together(&mut harness, &[destination, MANUAL, "Update check failed"]);
        harness.run();
        match destination {
            "Settings" => assert!(harness.state().settings_open),
            "About" => {
                assert!(harness.query_by_label("Back").is_some());
                assert!(
                    harness
                        .ctx
                        .content_rect()
                        .contains_rect(harness.get_by_label("Rusty Jenkins Tray").rect())
                );
            }
            "Hide to tray" => assert!(!harness.state().visible),
            "Quit" => assert_eq!(harness.state().updates.state(), State::Stopped),
            _ => unreachable!(),
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn monitor_update_navigation_reveals_an_unpublished_import_commit() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("legacy.json");
    std::fs::write(
        &source,
        br#"{"servers":[{"url":"https://imported.example/"}]}"#,
    )
    .unwrap();
    let (mut desktop, _, _) = removal_desktop(&root.path().join("settings.json"));
    let settings = desktop.settings.as_mut().unwrap();
    settings.import.path = source.to_string_lossy().into_owned();
    assert!(settings.inspect_import());
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while settings.import.busy() {
        assert!(std::time::Instant::now() < deadline);
        settings.poll_import();
        std::thread::yield_now();
    }
    assert!(settings.start_import());
    let (mut updates, calls, _send) = configured_updates();
    updates.set_automatic(false);
    desktop.updates = updates;

    let mut harness = minimum_monitor(desktop);
    activate(&mut harness, MANUAL);
    assert!(harness.state().settings_open);
    assert!(
        harness
            .state()
            .settings
            .as_ref()
            .unwrap()
            .import
            .committing()
    );
    assert!(harness.query_by_label("Application updates").is_none());
    assert_eq!(harness.state().updates.state(), State::Idle);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn project_picker_wins_over_same_frame_monitor_update_actions() {
    let root = tempfile::tempdir().unwrap();
    let (mut desktop, monitor, _) = removal_desktop(&root.path().join("settings.json"));
    let (mut updates, calls, send) = configured_updates();
    assert!(updates.request());
    send.send(Ok(None)).unwrap();
    desktop.updates = updates;
    let mut harness = minimum_monitor(desktop);
    complete(&mut harness, release::service::unix_now());
    click_together(
        &mut harness,
        &[
            "Manage projects for Production CI",
            MANUAL,
            "No newer compatible release",
        ],
    );
    harness.run();
    assert!(harness.state().settings_open);
    assert!(harness.query_by_label("Search projects").is_some());
    assert_eq!(harness.state().updates.state(), State::Current);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(monitor.borrow().refreshes, 0);
}
