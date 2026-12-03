use eframe::egui;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use rusty_jenkins_tray::{
    BuildResult, BuildStatus,
    config::Configuration,
    desktop::{Action, Desktop, DesktopError, Monitoring, Tray, load_configuration},
    jenkins::{DiscoveredJob, JobEntry},
    polling::{JobKey, JobView, PollReport, WorkerError, WorkerUpdate},
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

#[path = "support/legacy_import_desktop.rs"]
mod legacy_import_desktop;
#[path = "support/legacy_properties_desktop.rs"]
mod legacy_properties_desktop;
#[path = "support/monitor_project_address.rs"]
mod monitor_project_address;
#[path = "support/project_display_names_desktop.rs"]
mod project_display_names_desktop;
#[path = "support/settings_restart.rs"]
mod settings_restart;
#[path = "support/status_window_icon_desktop.rs"]
mod status_window_icon_desktop;

#[path = "support/desktop_theme.rs"]
mod desktop_theme;

#[path = "support/notification_activation.rs"]
mod notification_activation;

#[path = "support/choose_projects.rs"]
mod choose_projects;
#[path = "support/monitor_controller_groups.rs"]
mod monitor_controller_groups;
#[path = "support/monitor_queue_state.rs"]
mod monitor_queue_state;

#[path = "support/monitor_problems.rs"]
mod monitor_problems;

#[path = "support/monitor_sort.rs"]
mod monitor_sort;
#[path = "support/monitor_table.rs"]
mod monitor_table;

#[path = "support/compact_monitor.rs"]
mod compact_monitor;

#[path = "support/keyboard_access.rs"]
mod keyboard_access;

#[path = "support/tray_navigation.rs"]
mod tray_navigation;

#[path = "support/tray_build_status.rs"]
mod tray_build_status;

#[path = "support/monitor_update_status.rs"]
mod monitor_update_status;
#[path = "support/update_download_desktop.rs"]
mod update_download_desktop;

#[cfg(target_os = "macos")]
#[path = "support/package_native.rs"]
mod package_native;

type VerifyRefresh = Box<dyn Fn(&Configuration)>;

#[derive(Default)]
struct MonitorState {
    updates: Vec<WorkerUpdate>,
    refreshes: usize,
    cancels: usize,
    stops: usize,
    joins: usize,
    finished: bool,
    fail: bool,
    refresh_fail: bool,
    verify_refresh: Option<VerifyRefresh>,
}
struct Monitor(Rc<RefCell<MonitorState>>);
impl Monitoring for Monitor {
    fn updates(&mut self) -> Result<Vec<WorkerUpdate>, WorkerError> {
        let mut s = self.0.borrow_mut();
        if s.fail {
            Err(WorkerError::Closed)
        } else {
            Ok(std::mem::take(&mut s.updates))
        }
    }
    fn refresh(&mut self, configuration: &Configuration) -> Result<u64, WorkerError> {
        let mut s = self.0.borrow_mut();
        if let Some(verify) = &s.verify_refresh {
            verify(configuration);
        }
        if s.fail || s.refresh_fail {
            Err(WorkerError::Closed)
        } else {
            s.refreshes += 1;
            Ok(s.refreshes as u64)
        }
    }
    fn cancel(&mut self) {
        self.0.borrow_mut().cancels += 1;
    }
    fn stop(&mut self) {
        self.0.borrow_mut().stops += 1;
    }
    fn is_finished(&self) -> bool {
        self.0.borrow().finished
    }
    fn join(&mut self) -> Result<(), WorkerError> {
        let mut s = self.0.borrow_mut();
        s.joins += 1;
        if s.fail {
            Err(WorkerError::Panicked)
        } else {
            Ok(())
        }
    }
}
#[derive(Default)]
struct TrayState {
    actions: Vec<Action>,
    frames: Vec<(BuildStatus, u64)>,
    tooltips: Vec<String>,
    fail: bool,
}
struct FakeTray(Rc<RefCell<TrayState>>);
impl Tray for FakeTray {
    fn actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.0.borrow_mut().actions)
    }
    fn update(
        &mut self,
        update: rusty_jenkins_tray::desktop::TrayUpdate<'_>,
    ) -> Result<(), DesktopError> {
        let mut s = self.0.borrow_mut();
        if s.fail {
            Err(DesktopError::Tray)
        } else {
            s.frames.extend(update.frame);
            s.tooltips.extend(update.tooltip.map(str::to_owned));
            Ok(())
        }
    }
}
fn config() -> Configuration {
    let mut c = Configuration::default();
    c.add_server("https://ci.example/", "Production CI")
        .unwrap();
    c.set_selected(
        "https://ci.example/",
        &[DiscoveredJob {
            path: vec!["Platform".into(), "API".into()],
            job: JobEntry {
                name: "API".into(),
                url: "https://ci.example/job/api/".into(),
                class: None,
                color: None,
            },
        }],
        true,
    )
    .unwrap();
    c
}
fn update(id: u64) -> WorkerUpdate {
    let view=JobView {path:vec!["Platform".into(),"API".into()],snapshot:Some(serde_json::from_value(serde_json::json!({"name":"API","color":"red_anime","lastBuild":{"number":42,"building":false,"result":"FAILURE"}})).unwrap()),last_success:Some(Duration::from_secs(2)),error:None};
    let tray = view.status();
    WorkerUpdate {
        request_id: id,
        checked_at: time::UtcDateTime::UNIX_EPOCH,
        report: PollReport {
            started_at: Duration::ZERO,
            completed_at: Duration::from_secs(2),
            cancelled: false,
            jobs: BTreeMap::from([(
                JobKey {
                    controller: "https://ci.example/".into(),
                    relative_url: "job/api/".into(),
                },
                view,
            )]),
            tray,
        },
    }
}
fn setup(c: Configuration) -> (Desktop, Rc<RefCell<MonitorState>>, Rc<RefCell<TrayState>>) {
    let monitor = Rc::new(RefCell::new(MonitorState::default()));
    let tray = Rc::new(RefCell::new(TrayState::default()));
    (
        Desktop::new(
            c,
            Box::new(Monitor(monitor.clone())),
            Box::new(FakeTray(tray.clone())),
        ),
        monitor,
        tray,
    )
}

#[test]
fn monitor_last_check_uses_accepted_completion_and_preserves_stale_errors() {
    let initial = "Last check · 1970-01-01 00:00:00 UTC";
    let latest = "Last check · 2025-01-01 00:00:00 UTC";
    for dark in [false, true] {
        let (mut desktop, monitor, _) = setup(config());
        desktop.dark = dark;
        let mut harness = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        let ctx = harness.ctx.clone();
        assert!(harness.query_by_label_contains("Last check").is_none());

        let mut initial_cancellation = update(0);
        initial_cancellation.report.cancelled = true;
        monitor.borrow_mut().updates.push(initial_cancellation);
        harness.state_mut().tick(&ctx, 8_000);
        harness.run();
        assert!(harness.query_by_label_contains("Last check").is_none());

        monitor.borrow_mut().updates.push(update(0));
        harness.state_mut().tick(&ctx, 9_000);
        harness.run();
        let search = harness.get_by_label("Search jobs").rect();
        let label = harness.get_by_label(initial).rect();
        assert!(ctx.content_rect().contains_rect(label));
        assert!(label.top() >= search.top() && label.top() < search.bottom() + 30.0);

        harness.state_mut().action(Action::Refresh, &ctx);
        let later = time::UtcDateTime::from_unix_timestamp(1_735_689_600).unwrap();
        let mut obsolete = update(0);
        obsolete.checked_at = later;
        let mut cancelled = update(1);
        cancelled.report.cancelled = true;
        cancelled.checked_at = later;
        let mut empty = update(1);
        empty.report.jobs.clear();
        empty.checked_at = later;
        for update in [obsolete, cancelled, empty] {
            monitor.borrow_mut().updates.push(update);
            harness.state_mut().tick(&ctx, 10_000);
            harness.run();
            assert!(harness.query_by_label(initial).is_some());
        }

        let mut failed = update(1);
        failed.checked_at = later;
        failed.report.jobs.values_mut().next().unwrap().error =
            Some(rusty_jenkins_tray::polling::PollError::Read(
                rusty_jenkins_tray::jenkins::ReadError::Transport,
            ));
        monitor.borrow_mut().updates.push(failed);
        harness.state_mut().tick(&ctx, 11_000);
        harness.run();
        assert!(harness.query_by_label(latest).is_some());
        assert!(harness.query_by_label("Stale · Read(Transport)").is_some());

        monitor.borrow_mut().fail = true;
        harness.state_mut().tick(&ctx, 12_000);
        harness.run();
        assert!(harness.query_by_label(latest).is_some());
    }
}

#[test]
fn accepts_only_latest_revision_and_updates_animated_tray() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    desktop.action(Action::Refresh, &ctx);
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 0);
    assert!(desktop.report.is_none());
    monitor.borrow_mut().updates = vec![update(1)];
    desktop.tick(&ctx, 125);
    assert!(desktop.report.is_some());
    assert_eq!(
        tray.borrow().frames.last().unwrap().0.result,
        BuildResult::Failed
    );
    desktop.tick(&ctx, 250);
    assert_eq!(tray.borrow().frames.last().unwrap().1, 250);
    desktop.action(Action::Cancel, &ctx);
    assert_eq!(monitor.borrow().cancels, 1);
}

#[test]
fn close_hides_until_tray_fails_and_quit_waits_without_blocking() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    desktop.action(Action::Hide, &ctx);
    assert!(!desktop.visible);
    tray.borrow_mut().fail = true;
    desktop.tick(&ctx, 0);
    assert!(desktop.visible);
    assert_eq!(desktop.error, Some(DesktopError::Tray));
    desktop.action(Action::Hide, &ctx);
    assert!(desktop.visible);
    desktop.action(Action::Quit, &ctx);
    desktop.tick(&ctx, 125);
    assert_eq!(monitor.borrow().stops, 1);
    assert_eq!(monitor.borrow().joins, 0);
    assert!(!desktop.closed);
    monitor.borrow_mut().finished = true;
    desktop.tick(&ctx, 250);
    assert!(desktop.closed);
    assert_eq!(monitor.borrow().joins, 1);
}

#[test]
fn tray_actions_and_worker_errors_are_visible_and_redacted() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    tray.borrow_mut().actions = vec![Action::Hide, Action::Open, Action::Refresh, Action::Cancel];
    desktop.tick(&ctx, 0);
    assert!(desktop.visible);
    assert_eq!(monitor.borrow().refreshes, 1);
    monitor.borrow_mut().fail = true;
    desktop.action(Action::Refresh, &ctx);
    assert_eq!(desktop.error, Some(DesktopError::Worker));
    desktop.tick(&ctx, 125);
    desktop.action(Action::Quit, &ctx);
    monitor.borrow_mut().finished = true;
    desktop.tick(&ctx, 250);
    assert_eq!(desktop.error, Some(DesktopError::Worker));
}

#[test]
fn configuration_loads_read_only_and_rejects_corrupt_documents() {
    assert_eq!(load_configuration(None).unwrap(), Configuration::default());
    let temp = tempfile::tempdir().unwrap();
    let missing = temp.path().join("missing.json");
    assert!(
        load_configuration(Some(&missing))
            .unwrap()
            .servers()
            .is_empty()
    );
    assert!(!missing.exists());
    let corrupt = temp.path().join("corrupt.json");
    std::fs::write(&corrupt, "secret invalid bytes").unwrap();
    assert_eq!(
        load_configuration(Some(&corrupt)),
        Err(DesktopError::Configuration)
    );
    assert_eq!(
        load_configuration(Some(Path::new(""))),
        Err(DesktopError::Configuration)
    );
}

#[test]
fn invalid_cli_arguments_exit_with_redacted_usage() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .arg("--invalid")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("Usage: rusty-jenkins-tray")
    );
}

#[test]
fn startup_errors_remain_redacted_when_stderr_is_captured() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("private fixture settings.json");
    std::fs::write(&config, "private malformed settings").unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .arg("--config")
        .arg(&config)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim(),
        "Unable to read configuration."
    );
    assert_eq!(
        std::fs::read_to_string(config).unwrap(),
        "private malformed settings"
    );
}

#[cfg(target_os = "windows")]
#[test]
fn native_windows_application_has_gui_subsystem() {
    use std::io::{Read, Seek, SeekFrom};
    let mut executable = std::fs::File::open(env!("CARGO_BIN_EXE_rusty-jenkins-tray")).unwrap();
    let mut dos = [0; 64];
    executable.read_exact(&mut dos).unwrap();
    assert_eq!(&dos[..2], b"MZ");
    let offset = u32::from_le_bytes(dos[60..64].try_into().unwrap());
    executable.seek(SeekFrom::Start(offset.into())).unwrap();
    let mut pe = [0; 94];
    executable.read_exact(&mut pe).unwrap();
    assert_eq!(&pe[..4], b"PE\0\0");
    assert_eq!(u16::from_le_bytes(pe[24..26].try_into().unwrap()), 0x20b);
    assert_eq!(u16::from_le_bytes(pe[92..94].try_into().unwrap()), 2);
}

#[cfg(target_os = "windows")]
#[test]
#[ignore = "requires a signed-in Windows desktop; dismisses only its disposable startup dialog"]
fn native_windows_startup_dialog_reports_redacted_configuration_error() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("private fixture settings.json");
    std::fs::write(&config, "private malformed settings").unwrap();
    let powershell = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let fixture = include_str!("support/windows_startup_dialog.ps1");
    let encoded = STANDARD.encode(
        fixture
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let output = std::process::Command::new(powershell)
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
        .arg(encoded)
        .env(
            "RJT_DIALOG_FIXTURE_EXECUTABLE",
            env!("CARGO_BIN_EXE_rusty-jenkins-tray"),
        )
        .env("RJT_DIALOG_FIXTURE_CONFIGURATION", &config)
        .current_dir(directory.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(config).unwrap(),
        "private malformed settings"
    );
}

#[test]
#[ignore = "requires a native desktop; opens only fixture window/tray and writes app screenshots"]
fn executable_native_window_and_tray_smoke() {
    let directory = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .args(["--smoke", "--smoke-output"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "requires a native desktop; verifies fixture-only initial hidden startup and tray reopen"]
fn executable_background_native_window_and_tray_smoke() {
    let directory = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .args(["--smoke", "--background", "--smoke-output"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for name in ["desktop-smoke-light.png", "desktop-smoke-dark.png"] {
        assert!(directory.path().join(name).is_file());
    }
}

struct OwnedChild(std::process::Child);

impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "requires a native desktop; uses only owned empty settings and reaps both fixture processes"]
fn duplicate_foreground_native_process_is_consumed_by_the_existing_hidden_owner() {
    use rusty_jenkins_tray::desktop::instance::InstanceGuard;
    use std::{
        process::{Command, Stdio},
        time::Instant,
    };
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    std::fs::write(&path, br#"{"version":1,"servers":[]}"#).unwrap();
    let mut owner = OwnedChild(
        Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
            .args(["--background", "--config"])
            .arg(&path)
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    while !root.path().join("settings.json.startup-journal").exists() {
        assert!(
            owner.0.try_wait().unwrap().is_none(),
            "native owner exited before readiness"
        );
        assert!(
            Instant::now() < deadline,
            "native owner readiness timed out"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(InstanceGuard::acquire(&path).unwrap().is_none());
    let mut duplicate = OwnedChild(
        Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
            .arg("--config")
            .arg(&path)
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    loop {
        if let Some(status) = duplicate.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "duplicate did not exit without starting a session"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    while root.path().join("settings.json.instance.open").exists() {
        assert!(owner.0.try_wait().unwrap().is_none());
        assert!(
            Instant::now() < deadline,
            "native event loop did not consume reveal"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(owner.0.try_wait().unwrap().is_none());
    assert!(InstanceGuard::acquire(&path).unwrap().is_none());
    drop(owner);
    assert!(InstanceGuard::acquire(&path).unwrap().is_some());
}

#[test]
fn background_session_reopens_and_tray_failure_reveals_a_hidden_window() {
    for failed in [false, true] {
        let (mut desktop, _, tray) = setup(Configuration::default());
        desktop.visible = false;
        let ctx = egui::Context::default();
        if failed {
            tray.borrow_mut().fail = true;
            desktop.tick(&ctx, 0);
            assert_eq!(desktop.error, Some(DesktopError::Tray));
        } else {
            desktop.action(Action::Open, &ctx);
        }
        assert!(desktop.visible);
    }
}

#[test]
fn automatic_update_preference_applies_before_startup_and_preserves_alerts_and_monitoring() {
    use rusty_jenkins_tray::{
        alerts::{AlertBackend, AlertError, AlertMessage, AlertService, Permission},
        config::ConfigStore,
        desktop::settings::ControllerSettings,
        release::{
            VerifiedRelease,
            service::{CheckSource, Error, State, UpdateService},
        },
    };
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    };
    struct Source(Arc<AtomicUsize>);
    impl CheckSource for Source {
        fn check(&self, _: &AtomicBool) -> Result<Option<VerifiedRelease>, Error> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(None)
        }
    }
    struct AlertGate(
        mpsc::Sender<()>,
        Mutex<mpsc::Receiver<()>>,
        mpsc::Sender<()>,
    );
    impl AlertBackend for AlertGate {
        fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
            self.0.send(()).unwrap();
            self.1.lock().unwrap().recv().unwrap();
            Ok(Permission::Granted)
        }
        fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
            self.2.send(()).unwrap();
            Ok(())
        }
    }
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            c.set_automatic_update_checks(false);
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    let calls = Arc::new(AtomicUsize::new(0));
    desktop.updates = UpdateService::new(Arc::new(Source(calls.clone())));
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    assert!(!desktop.updates.automatic());
    assert_eq!(desktop.updates.state(), State::Idle);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let mut h = Harness::builder()
        .with_size([1000.0, 1800.0])
        .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    h.get_by_label("Acknowledge build").click_accesskit();
    h.run();
    // Hold an accepted alert while changing only local presentation/update preferences.
    let (started, waiting) = mpsc::channel();
    let (release, held) = mpsc::channel();
    let (sent, delivered_after) = mpsc::channel();
    h.state_mut().alerts = Some(AlertService::spawn(Box::new(AlertGate(
        started,
        Mutex::new(held),
        sent,
    ))));
    h.state_mut()
        .alerts
        .as_mut()
        .unwrap()
        .submit(AlertMessage::test(false))
        .unwrap();
    waiting.recv_timeout(Duration::from_secs(2)).unwrap();
    let activity = h.state().activity.len();
    h.get_by_label("Dark theme").click_accesskit();
    h.run();
    assert!(h.state().dark);
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(h.state().activity.len(), activity);
    h.get_by_label("Settings").click_accesskit();
    h.run();
    h.get_by_label("General").click_accesskit();
    h.run();
    h.state_mut().settings.as_mut().unwrap().name = "Retained draft".into();
    h.get_by_label("Automatically check for updates")
        .click_accesskit();
    h.run();
    assert!(h.state().configuration.automatic_update_checks());
    assert!(h.state().updates.automatic());
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(h.state().activity.len(), activity);
    assert_eq!(h.state().status().result, BuildResult::Successful);
    assert_eq!(h.state().settings.as_ref().unwrap().name, "Retained draft");
    h.get_by_label("Use Jenkins project display names")
        .click_accesskit();
    h.run();
    assert!(h.state().configuration.show_project_display_names());
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(h.state().activity.len(), activity);
    assert_eq!(h.state().status().result, BuildResult::Successful);
    h.get_by_label("Show build status in window icon")
        .click_accesskit();
    h.run();
    assert!(h.state().configuration.status_window_icon());
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(h.state().activity.len(), activity);
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    h.get_by_label("Treat unstable builds as failed for notifications")
        .click_accesskit();
    h.run();
    assert!(
        h.state()
            .configuration
            .notifications()
            .treat_unstable_as_failed
    );
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(h.state().activity.len(), activity);
    release.send(()).unwrap();
    delivered_after
        .recv_timeout(Duration::from_secs(2))
        .unwrap();
    h.get_by_label("General").click_accesskit();
    h.run();
    let saved_bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    h.get_by_label("Automatically check for updates")
        .click_accesskit();
    h.run();
    assert!(h.state().configuration.automatic_update_checks());
    assert!(h.state().updates.automatic());
    assert!(
        h.query_by_label_contains("Unable to save settings.")
            .is_some()
    );
    assert_eq!(monitor.borrow().refreshes, 0);
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, saved_bytes).unwrap();
    // Combined notification and update edits still avoid a Jenkins refresh.
    let settings = h.state_mut().settings.as_mut().unwrap();
    settings.set_automatic_update_checks(false).unwrap();
    let mut notifications = settings.configuration().notifications().clone();
    notifications.enabled = false;
    settings.set_notifications(notifications).unwrap();
    h.state_mut().settings_changed(&egui::Context::default());
    assert!(!h.state().updates.automatic());
    assert_eq!(monitor.borrow().refreshes, 0);
    h.get_by_label("About").click_accesskit();
    h.run();
    assert!(
        h.query_by_label("Automatic update checks are disabled. You can still check manually.")
            .is_some()
    );
    h.get_by_label("Check for updates").click_accesskit();
    h.run();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().updates.state() == State::Checking {
        h.state_mut().tick(&egui::Context::default(), 1);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(!h.state().updates.automatic());
}

#[test]
fn about_navigation_discards_same_frame_automatic_preference_save() {
    use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    ConfigStore::open(&path)
        .unwrap()
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let (mut desktop, monitor, _) = setup(config());
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    desktop.settings_open = true;
    let mut h = Harness::builder()
        .with_size([1000.0, 1800.0])
        .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    h.get_by_label("General").click_accesskit();
    h.run();
    h.get_by_label("About").click_accesskit();
    h.get_by_label("Automatically check for updates")
        .click_accesskit();
    h.run();
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert!(h.state().configuration.automatic_update_checks());
    assert_eq!(monitor.borrow().refreshes, 0);
    assert!(
        h.query_by_label("Automatic update checks are enabled for configured builds.")
            .is_some()
    );
}

#[test]
fn update_controls_are_explicit_and_quit_waits_responsively_for_pending_checks() {
    use rusty_jenkins_tray::release::service::{CheckSource, Error, State, UpdateService};
    use rusty_jenkins_tray::release::{VerifiedRelease, transport::TransportError};
    use std::sync::{Arc, Mutex, atomic::AtomicBool, mpsc};
    struct Source(Mutex<mpsc::Receiver<()>>);
    impl CheckSource for Source {
        fn check(&self, _: &AtomicBool) -> Result<Option<VerifiedRelease>, Error> {
            self.0.lock().unwrap().recv().unwrap();
            Ok(None)
        }
    }
    let (mut desktop, monitor, _) = setup(config());
    let (tx, rx) = mpsc::channel();
    desktop.updates = UpdateService::new(Arc::new(Source(Mutex::new(rx))));
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Check for updates").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(h.state().updates.state(), State::Checking);
    assert!(h.query_by_label("Checking for updates…").is_some());
    assert!(
        h.get_by_label("Check for updates")
            .accesskit_node()
            .is_disabled()
    );
    let ctx = egui::Context::default();
    h.state_mut().action(Action::Cancel, &ctx);
    assert_eq!(monitor.borrow().cancels, 1);
    assert_eq!(h.state().updates.state(), State::Checking);
    h.state_mut().action(Action::Quit, &ctx);
    monitor.borrow_mut().finished = true;
    h.state_mut().tick(&ctx, 1);
    assert!(!h.state().closed);
    tx.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !h.state().closed {
        h.state_mut().tick(&ctx, 2);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(h.state().updates.state(), State::Stopped);
    assert!(
        !Error::Transport(TransportError::Network)
            .to_string()
            .is_empty()
    );
}

#[test]
fn update_about_reports_results_and_navigation_does_not_dispatch_a_departing_request() {
    use ed25519_dalek::Signer;
    use rusty_jenkins_tray::release::{
        self,
        service::{CheckSource, Error, State, UpdateService},
        transport::TransportError,
    };
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    };
    let now = release::service::unix_now();
    let mut document: serde_json::Value =
        serde_json::from_str(include_str!("../docs/release-manifest.example.json")).unwrap();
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
    type Outcome = Result<Option<release::VerifiedRelease>, Error>;
    struct Source(Arc<AtomicUsize>, Mutex<std::collections::VecDeque<Outcome>>);
    impl CheckSource for Source {
        fn check(&self, _: &AtomicBool) -> Outcome {
            self.0.fetch_add(1, Ordering::SeqCst);
            self.1.lock().unwrap().pop_front().unwrap()
        }
    }
    let calls = Arc::new(AtomicUsize::new(0));
    let (mut desktop, _, _) = setup(config());
    desktop.updates = UpdateService::new(Arc::new(Source(
        calls.clone(),
        Mutex::new(
            [
                Ok(None),
                Err(Error::Transport(TransportError::Network)),
                Ok(Some(offer)),
            ]
            .into(),
        ),
    )));
    let mut h = Harness::builder()
        .with_size([960.0, 1000.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("About").click_accesskit();
    h.get_by_label("Check for updates").click_accesskit();
    h.run();
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.state().updates.state(), State::Idle);
    for expected in [
        State::Current,
        State::Failed(Error::Transport(TransportError::Network)),
        State::Available,
    ] {
        h.get_by_label("Check for updates").click_accesskit();
        h.run();
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while h.state().updates.state() == State::Checking {
            h.state_mut().tick(&egui::Context::default(), 1);
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        h.run();
        assert_eq!(h.state().updates.state(), expected);
        assert!(h.query_by_label(&h.state().updates.message()).is_some());
    }
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    for updates in [
        UpdateService::default(),
        UpdateService::from_build_inputs(Some("invalid"), None, None, "macos", "aarch64"),
    ] {
        let (mut desktop, _, _) = setup(config());
        desktop.updates = updates;
        let mut h = Harness::builder()
            .with_size([960.0, 1000.0])
            .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        h.get_by_label("About").click_accesskit();
        h.run();
        assert!(h.query_by_label(&h.state().updates.message()).is_some());
        assert!(
            h.get_by_label("Check for updates")
                .accesskit_node()
                .is_disabled()
        );
    }
}

#[test]
fn compact_header_retains_theme_and_keyboard_controls_at_narrow_width() {
    for width in [640.0, 960.0] {
        let (desktop, monitor, _) = setup(config());
        let mut h = Harness::builder()
            .with_size([width, 680.0])
            .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        assert!(h.query_by_label("Your builds, at a glance.").is_none());
        if width == 960.0 {
            assert!(h.get_by_label("Search jobs").rect().top() < 140.0);
        }
        for label in [
            "Refresh",
            "Cancel refresh",
            "Hide to tray",
            "Quit",
            "Search jobs",
        ] {
            assert!(h.query_by_label(label).is_some());
        }
        h.get_by_label("Refresh").focus();
        h.run();
        assert!(h.get_by_label("Refresh").is_focused());
        let button = h.get_by_label("Refresh").rect();
        assert!(
            h.output().shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Rect(rect)
                if rect.fill == egui::Color32::TRANSPARENT
                    && rect.stroke.width >= 2.0
                    && rect.rect.contains_rect(button.expand(1.0)))
            }),
            "keyboard focus must have a visible outer ring"
        );
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(monitor.borrow().refreshes, 1);
        h.get_by_label("Dark theme").click();
        h.run();
        assert!(h.state().dark);
        h.get_by_label("Dark theme").click();
        h.run();
        assert!(!h.state().dark);
    }
}

#[test]
fn readable_typography_keeps_settings_and_font_notice_reachable_at_minimum_size() {
    use rusty_jenkins_tray::desktop::settings::ControllerSettings;
    for dark in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (mut desktop, _, _) = setup(config());
        desktop.dark = dark;
        let mut settings = ControllerSettings::open(&root.path().join("settings.json")).unwrap();
        settings.set_dark_theme(dark).unwrap();
        desktop.settings = Some(settings);
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
        h.get_by_label("Settings").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("General").click_accesskit();
        h.run();
        h.get_by_label("Automatically check for updates")
            .scroll_to_me();
        h.run();
        let rect = h.get_by_label("Automatically check for updates").rect();
        assert!(rect.top() >= 0.0 && rect.bottom() <= 420.0);
        h.get_by_label("Automatically check for updates").focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();
        assert!(!h.state().configuration.automatic_update_checks());
        h.get_by_label("About").click();
        h.run();
        h.get_by_label("Font license (Source Sans 3)")
            .scroll_to_me();
        h.run();
        let rect = h.get_by_label("Font license (Source Sans 3)").rect();
        assert!(rect.top() >= 0.0 && rect.bottom() <= 420.0);
        h.get_by_label("Font license (Source Sans 3)").click();
        h.run();
        assert!(
            h.query_by_label_contains("Copyright 2010-2024 Adobe")
                .is_some()
        );
        assert!(
            h.query_by_label_contains("SIL OPEN FONT LICENSE Version 1.1")
                .is_some()
        );
        h.get_by_label("Back").click();
        h.run();
        h.get_by_label("Back to monitor").click();
        h.run();
        assert!(h.query_by_label("Search jobs").is_some());
        assert_eq!(h.state().dark, dark);
    }
}

#[test]
fn real_widgets_search_switch_theme_refresh_and_acknowledge() {
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(harness.query_by_label("Production CI").is_some());
    assert!(harness.query_by_label("Platform / API").is_some());
    harness.get_by_label("Search jobs").click();
    harness.get_by_label("Search jobs").type_text("nomatch");
    harness.run();
    assert!(
        harness
            .query_by_label("No jobs match your search.")
            .is_some()
    );
    harness.state_mut().search = "pLaTfOrM".into();
    harness.run();
    harness.get_by_label("Dark theme").click();
    harness.run();
    assert!(harness.state().dark);
    harness.get_by_label("Refresh").click();
    harness.run();
    assert_eq!(monitor.borrow().refreshes, 1);
    harness.get_by_label("Acknowledge build").click();
    harness.run();
    assert_eq!(harness.state().status().result, BuildResult::Successful);
    harness.get_by_label("Clear acknowledgement").click();
    harness.run();
    assert_eq!(harness.state().status().result, BuildResult::Failed);
    harness.get_by_label("Acknowledge project").click();
    harness.run();
    assert!(!harness.state().status().building);
}

#[test]
fn empty_window_explains_configuration_and_can_cancel_and_quit() {
    let (desktop, monitor, _) = setup(Configuration::default());
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(harness.query_by_label("No monitored jobs yet.").is_some());
    harness.get_by_label("Cancel refresh").click();
    harness.run();
    assert_eq!(monitor.borrow().cancels, 1);
    harness.get_by_label("Hide to tray").click();
    harness.run();
    assert!(!harness.state().visible);
    harness.get_by_label("Quit").click();
    harness.run();
    assert_eq!(monitor.borrow().stops, 1);
}

#[test]
fn native_close_requests_hide_with_tray_and_quit_without_it() {
    for tray_failed in [false, true] {
        let (mut desktop, monitor, tray) = setup(Configuration::default());
        let ctx = egui::Context::default();
        tray.borrow_mut().fail = tray_failed;
        desktop.tick(&ctx, 0);
        let mut input = egui::RawInput::default();
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .events
            .push(egui::ViewportEvent::Close);
        let mut output = ctx.run_pass(input, |ctx| desktop.tick(ctx, 125));
        output.textures_delta.clear();
        assert_eq!(monitor.borrow().stops, usize::from(tray_failed));
        assert_eq!(desktop.visible, tray_failed);
        if tray_failed {
            desktop.action(Action::Refresh, &ctx);
            assert_eq!(monitor.borrow().refreshes, 0);
        } else {
            tray.borrow_mut().actions.push(Action::Open);
            let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| desktop.tick(ctx, 250));
            output.textures_delta.clear();
            assert!(desktop.visible);
            assert_eq!(monitor.borrow().stops, 0);
        }
    }
}

#[test]
fn error_stale_waiting_and_optional_details_render_as_readable_text() {
    let (desktop, _, _) = setup(config());
    let harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(harness.query_by_label("Connecting to Jenkins…").is_some());
    for result in ["yellow", "grey"] {
        let (mut desktop, monitor, _) = setup(config());
        desktop
            .configuration
            .add_server("https://empty.example/", "Empty server")
            .unwrap();
        let mut update = update(0);
        let view = update.report.jobs.values_mut().next().unwrap();
        view.snapshot.as_mut().unwrap().color = result.into();
        view.snapshot.as_mut().unwrap().last_build = None;
        view.error = Some(rusty_jenkins_tray::polling::PollError::Read(
            rusty_jenkins_tray::jenkins::ReadError::Transport,
        ));
        monitor.borrow_mut().updates = vec![update];
        monitor.borrow_mut().finished = false;
        desktop.tick(&egui::Context::default(), 0);
        desktop.error = Some(DesktopError::Worker);
        desktop.action(Action::Quit, &egui::Context::default());
        let harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        assert!(harness.query_by_label("Stale · Read(Transport)").is_some());
        assert!(harness.query_by_label("Stopping monitoring…").is_some());
        assert!(
            harness
                .query_by_label(
                    "Monitoring stopped unexpectedly. Restart the application to reconnect."
                )
                .is_some()
        );
    }
    for error in [
        DesktopError::Arguments,
        DesktopError::Configuration,
        DesktopError::Tray,
        DesktopError::Window,
        DesktopError::Worker,
    ] {
        let text = error.to_string();
        assert!(!text.is_empty());
        assert!(!text.contains("secret"));
    }
}

#[test]
fn stopped_monitor_cannot_leave_a_healthy_or_animated_tray() {
    for (color, expected) in [
        ("blue_anime", BuildResult::Indeterminate),
        ("yellow_anime", BuildResult::Unstable),
        ("red_anime", BuildResult::Failed),
    ] {
        let (mut desktop, monitor, tray) = setup(config());
        let ctx = egui::Context::default();
        let mut report = update(0);
        report
            .report
            .jobs
            .values_mut()
            .next()
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .color = color.into();
        let raw = report.report.clone();
        monitor.borrow_mut().updates = vec![report];
        desktop.tick(&ctx, 0);
        desktop.action(Action::Hide, &ctx);
        monitor.borrow_mut().fail = true;
        desktop.tick(&ctx, 125);
        let expected = BuildStatus {
            result: expected,
            building: false,
            stuck: false,
        };
        assert_eq!(desktop.status(), expected);
        assert_eq!(tray.borrow().frames.last().unwrap().0, expected);
        assert_eq!(desktop.report, Some(raw));
        assert_eq!(desktop.error, Some(DesktopError::Worker));
        // A later tray failure must not erase knowledge that monitoring stopped.
        tray.borrow_mut().fail = true;
        desktop.error = Some(DesktopError::Tray);
        assert_eq!(desktop.status(), expected);
    }
    let (mut desktop, monitor, _) = setup(Configuration::default());
    monitor.borrow_mut().fail = true;
    desktop.tick(&egui::Context::default(), 0);
    assert_eq!(desktop.status().result, BuildResult::Indeterminate);
}

#[test]
fn durable_settings_prune_removed_jobs_and_reject_obsolete_reports() {
    use rusty_jenkins_tray::desktop::settings::ControllerSettings;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            c.add_server("https://other.example/", "Other")?;
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings_changed(&egui::Context::default());
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    monitor.borrow_mut().updates = vec![update(0)];
    let ctx = egui::Context::default();
    desktop.tick(&ctx, 0);
    desktop.settings_changed(&ctx);
    assert_eq!(monitor.borrow().refreshes, 1);
    assert_eq!(desktop.report.as_ref().unwrap().jobs.len(), 1);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Acknowledge project").click();
    harness.run();
    harness.get_by_label("Settings").click();
    harness.run();
    harness.get_by_label("Production CI").click();
    harness.run();
    harness.get_by_label("Cancel edit").click();
    harness.run();
    // Save a label edit; unaffected acknowledgements stay effective.
    harness.state_mut().settings.as_mut().unwrap().name = "Renamed".into();
    harness.get_by_label("Save server").click();
    harness.run();
    assert_eq!(harness.state().status().result, BuildResult::Successful);
    assert_eq!(monitor.borrow().refreshes, 2);
    harness.get_by_label("Remove server").click();
    harness.run();
    harness.get_by_label("Confirm removal").click();
    harness.run();
    assert!(harness.state().report.as_ref().unwrap().jobs.is_empty());
    assert_eq!(harness.state().status().result, BuildResult::Unknown);
    assert_eq!(monitor.borrow().refreshes, 3);
    monitor.borrow_mut().updates = vec![update(2)];
    harness.state_mut().tick(&ctx, 125);
    assert!(harness.state().report.as_ref().unwrap().jobs.is_empty());
    harness.get_by_label("Back to monitor").click();
    harness.run();
    assert!(!harness.state().settings_open);
    // A successful save remains durable even when its refresh cannot be queued.
    harness
        .state_mut()
        .settings
        .as_mut()
        .unwrap()
        .select("https://other.example/");
    harness.state_mut().settings.as_mut().unwrap().name = "Durable".into();
    harness
        .state_mut()
        .settings
        .as_mut()
        .unwrap()
        .save()
        .unwrap();
    monitor.borrow_mut().fail = true;
    harness.state_mut().settings_changed(&ctx);
    assert_eq!(
        harness.state().configuration.servers()["https://other.example/"].display_name,
        "Durable"
    );
    assert_eq!(harness.state().error, Some(DesktopError::Worker));
}

#[test]
fn first_settings_save_before_any_report_requests_monitoring() {
    let directory = tempfile::tempdir().unwrap();
    let (mut desktop, monitor, _) = setup(Configuration::default());
    // An unavailable settings page remains escapable for controlled hosts.
    desktop.settings_open = true;
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Back to monitor").click();
    harness.run();
    harness.state_mut().settings = Some(
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(
            &directory.path().join("settings.json"),
        )
        .unwrap(),
    );
    harness.get_by_label("Settings").click();
    harness.run();
    let editor = harness.state_mut().settings.as_mut().unwrap();
    editor.name = "New CI".into();
    editor.url = "https://new.example/".into();
    harness.get_by_label("Save server").click();
    harness.run();
    assert_eq!(monitor.borrow().refreshes, 1);
    assert!(harness.state().report.is_none());
    assert!(
        harness
            .state()
            .configuration
            .servers()
            .contains_key("https://new.example/")
    );
}

#[test]
fn settings_page_shows_monitor_failure_without_misreporting_a_durable_save() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let (mut desktop, monitor, _) = setup(Configuration::default());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    desktop.settings_open = true;
    let editor = desktop.settings.as_mut().unwrap();
    editor.name = "Durable CI".into();
    editor.url = "https://ci.example/".into();
    monitor.borrow_mut().fail = true;
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Save server").click();
    harness.run();
    assert_eq!(
        rusty_jenkins_tray::config::ConfigStore::open(&path)
            .unwrap()
            .config(),
        &harness.state().configuration
    );
    assert!(harness.state().settings.as_ref().unwrap().error.is_none());
    assert!(
        harness
            .query_by_label(
                "Monitoring stopped unexpectedly. Restart the application to reconnect."
            )
            .is_some()
    );
    harness
        .state_mut()
        .action(Action::Quit, &egui::Context::default());
    harness.run();
    assert!(harness.query_by_label("Stopping monitoring…").is_some());
}

#[test]
fn queued_old_report_cannot_restore_removed_jobs_after_refresh_submission_fails() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|configuration| {
            *configuration = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    let ctx = egui::Context::default();
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 0);
    let editor = desktop.settings.as_mut().unwrap();
    editor.select("https://ci.example/");
    editor.request_remove();
    editor.confirm_remove().unwrap();
    monitor.borrow_mut().refresh_fail = true;
    desktop.settings_changed(&ctx);
    assert!(desktop.report.as_ref().unwrap().jobs.is_empty());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 125);
    assert!(desktop.report.as_ref().unwrap().jobs.is_empty());
    assert_eq!(desktop.status().result, BuildResult::Indeterminate);
}

#[test]
fn quit_waits_for_discovery_without_blocking_the_desktop_thread() {
    use rusty_jenkins_tray::desktop::projects::{DiscoverySource, DiscoveryWorker, ProjectsError};
    use std::sync::mpsc;
    struct Gated {
        started: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl DiscoverySource for Gated {
        fn discover(
            &mut self,
            _: &str,
            _: &dyn Fn() -> bool,
        ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
            self.started.send(()).unwrap();
            self.release.recv_timeout(Duration::from_secs(3)).unwrap();
            Ok(vec![])
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    let (started, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let mut settings =
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap();
    settings.attach_discovery(DiscoveryWorker::spawn(Box::new(Gated {
        started,
        release: wait,
    })));
    settings.select("https://ci.example/");
    ready.recv_timeout(Duration::from_secs(3)).unwrap();
    desktop.settings = Some(settings);
    monitor.borrow_mut().finished = true;
    let ctx = egui::Context::default();
    desktop.action(Action::Quit, &ctx);
    desktop.tick(&ctx, 0);
    assert!(!desktop.closed);
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !desktop.closed {
        desktop.tick(&ctx, 125);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(desktop.error, None);
}

#[test]
fn project_checkbox_and_clear_publish_monitoring_revisions_after_persistence() {
    use rusty_jenkins_tray::desktop::projects::{DiscoverySource, DiscoveryWorker, ProjectsError};
    struct Source;
    impl DiscoverySource for Source {
        fn discover(
            &mut self,
            _: &str,
            _: &dyn Fn() -> bool,
        ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
            Ok(vec![DiscoveredJob {
                path: vec!["Platform".into(), "API".into()],
                job: JobEntry {
                    name: "API".into(),
                    url: "https://ci.example/job/api/".into(),
                    class: None,
                    color: Some("blue".into()),
                },
            }])
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            c.clear_selected("https://ci.example/")
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    let mut settings =
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap();
    settings.attach_discovery(DiscoveryWorker::spawn(Box::new(Source)));
    settings.select("https://ci.example/");
    desktop.settings = Some(settings);
    let ctx = egui::Context::default();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while desktop.settings.as_ref().unwrap().loading {
        desktop.tick(&ctx, 0);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Settings").click();
    harness.run();
    harness.get_by_label("Platform / API").scroll_to_me();
    harness.run();
    harness.get_by_label("Platform / API").click();
    harness.run();
    assert_eq!(monitor.borrow().refreshes, 1);
    assert_eq!(
        rusty_jenkins_tray::config::ConfigStore::open(&path)
            .unwrap()
            .config(),
        &harness.state().configuration
    );
    monitor.borrow_mut().updates = vec![update(1)];
    harness.state_mut().tick(&ctx, 0);
    assert_eq!(harness.state().status().result, BuildResult::Failed);
    harness.get_by_label("Clear all choices").scroll_to_me();
    harness.run();
    harness.get_by_label("Clear all choices").click();
    harness.run();
    assert_eq!(monitor.borrow().refreshes, 2);
    assert!(harness.state().report.as_ref().unwrap().jobs.is_empty());
}

#[test]
fn a_panicked_discovery_worker_is_joined_and_exit_stays_explicit() {
    use rusty_jenkins_tray::desktop::projects::{DiscoverySource, DiscoveryWorker, ProjectsError};
    struct Panic;
    impl DiscoverySource for Panic {
        fn discover(
            &mut self,
            _: &str,
            _: &dyn Fn() -> bool,
        ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
            panic!("injected discovery panic");
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut settings =
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap();
    settings.name = "CI".into();
    settings.url = "https://ci.example/".into();
    settings.save().unwrap();
    settings.attach_discovery(DiscoveryWorker::spawn(Box::new(Panic)));
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !settings.discovery_finished() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    let (mut desktop, monitor, _) = setup(settings.configuration().clone());
    desktop.settings = Some(settings);
    monitor.borrow_mut().finished = true;
    let ctx = egui::Context::default();
    desktop.action(Action::Quit, &ctx);
    desktop.tick(&ctx, 0);
    assert!(desktop.closed);
    assert_eq!(desktop.error, Some(DesktopError::Worker));
}

#[test]
fn project_choices_remain_reachable_at_the_minimum_native_window_size() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, _, _) = setup(store.config().clone());
    let mut settings =
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap();
    settings.select("https://ci.example/");
    desktop.settings = Some(settings);
    desktop.settings_open = true;
    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 420.0))
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Platform / API").scroll_to_me();
    harness.run();
    assert!(harness.get_by_label("Platform / API").rect().max.y <= 420.0);
    harness.get_by_label("Platform / API").click();
    harness.run();
    assert!(
        harness.state().configuration.servers()["https://ci.example/"]
            .selected
            .is_empty()
    );
}

#[test]
fn credential_completion_refreshes_hidden_settings_and_quit_waits_for_mutation() {
    use rusty_jenkins_tray::{
        credentials::{CredentialError, Credentials},
        desktop::authentication::{CredentialBackend, CredentialWorker},
    };
    use std::sync::mpsc;
    struct Gate {
        started: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl CredentialBackend for Gate {
        fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
            Ok(false)
        }
        fn save(&mut self, _: &str, _: &Credentials) -> Result<(), CredentialError> {
            self.started.send(()).unwrap();
            self.release.recv_timeout(Duration::from_secs(3)).unwrap();
            Ok(())
        }
        fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
            Ok(())
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    let mut settings =
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap();
    let (started, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    settings
        .authentication
        .attach(CredentialWorker::spawn(Box::new(Gate {
            started,
            release: wait,
        })));
    settings.select("https://ci.example/");
    settings.authentication.username.push_str("user");
    settings.authentication.token.push_str("token");
    settings.authentication.save().unwrap();
    ready.recv_timeout(Duration::from_secs(3)).unwrap();
    settings.url = "https://new.example/".into();
    assert!(settings.save().is_err());
    assert!(!settings.select("https://missing.example/"));
    settings.new_server();
    settings.request_remove();
    assert!(settings.confirm_remove().is_err());
    desktop.settings = Some(settings);
    for destination in [Action::About, Action::Settings] {
        desktop.action(destination, &egui::Context::default());
        assert!(desktop.settings.as_ref().unwrap().authentication.busy());
        assert!(
            desktop
                .settings
                .as_ref()
                .unwrap()
                .authentication
                .token
                .is_empty()
        );
    }
    release.send(()).unwrap();
    let ctx = egui::Context::default();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while desktop.settings.as_ref().unwrap().authentication.busy() {
        desktop.tick(&ctx, 0);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(monitor.borrow().refreshes, 1);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 0);
    assert!(desktop.report.is_none());
    let editor = desktop.settings.as_mut().unwrap();
    editor.authentication.username.push_str("user");
    editor.authentication.token.push_str("next-token");
    editor.authentication.save().unwrap();
    ready.recv_timeout(Duration::from_secs(3)).unwrap();
    monitor.borrow_mut().finished = true;
    desktop.action(Action::Quit, &ctx);
    desktop.tick(&ctx, 125);
    assert!(!desktop.closed);
    release.send(()).unwrap();
    while !desktop.closed {
        desktop.tick(&ctx, 250);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(desktop.error, None);
}

#[test]
fn credential_drafts_clear_when_settings_are_left_or_the_window_hides() {
    let directory = tempfile::tempdir().unwrap();
    let (mut desktop, _, _) = setup(Configuration::default());
    desktop.settings = Some(
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(
            &directory.path().join("settings.json"),
        )
        .unwrap(),
    );
    desktop.settings_open = true;
    desktop
        .settings
        .as_mut()
        .unwrap()
        .authentication
        .token
        .push_str("private-token");
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Back to monitor").click();
    harness.run();
    assert!(
        harness
            .state()
            .settings
            .as_ref()
            .unwrap()
            .authentication
            .token
            .is_empty()
    );
    harness
        .state_mut()
        .settings
        .as_mut()
        .unwrap()
        .authentication
        .token
        .push_str("another-token");
    harness
        .state_mut()
        .action(Action::Hide, &egui::Context::default());
    assert!(
        harness
            .state()
            .settings
            .as_ref()
            .unwrap()
            .authentication
            .token
            .is_empty()
    );
}
#[test]
fn credential_worker_panic_is_joined_during_desktop_exit() {
    use rusty_jenkins_tray::{
        credentials::{CredentialError, Credentials},
        desktop::authentication::{CredentialBackend, CredentialWorker},
    };
    struct Panic;
    impl CredentialBackend for Panic {
        fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
            panic!("injected panic")
        }
        fn save(&mut self, _: &str, _: &Credentials) -> Result<(), CredentialError> {
            unreachable!()
        }
        fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
            unreachable!()
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let (mut desktop, monitor, _) = setup(Configuration::default());
    let mut settings = rusty_jenkins_tray::desktop::settings::ControllerSettings::open(
        &directory.path().join("settings.json"),
    )
    .unwrap();
    settings
        .authentication
        .attach(CredentialWorker::spawn(Box::new(Panic)));
    settings.authentication.bind(Some("https://ci.example/"));
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !settings.authentication.is_finished() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    desktop.settings = Some(settings);
    monitor.borrow_mut().finished = true;
    let ctx = egui::Context::default();
    desktop.action(Action::Quit, &ctx);
    desktop.tick(&ctx, 0);
    assert!(desktop.closed);
    assert_eq!(desktop.error, Some(DesktopError::Worker));
}

#[test]
fn credential_failure_stays_visible_after_leaving_settings() {
    use rusty_jenkins_tray::{
        credentials::{CredentialError, Credentials},
        desktop::authentication::{CredentialBackend, CredentialWorker},
    };
    use std::sync::mpsc;
    struct Fails {
        started: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl CredentialBackend for Fails {
        fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
            Ok(false)
        }
        fn save(&mut self, _: &str, _: &Credentials) -> Result<(), CredentialError> {
            self.started.send(()).unwrap();
            self.release.recv_timeout(Duration::from_secs(3)).unwrap();
            Err(CredentialError::Unavailable)
        }
        fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
            Ok(())
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let (mut desktop, monitor, _) = setup(Configuration::default());
    let mut settings =
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap();
    settings.name = "CI".into();
    settings.url = "https://ci.example/".into();
    settings.save().unwrap();
    desktop.configuration = settings.configuration().clone();
    let (started, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    settings
        .authentication
        .attach(CredentialWorker::spawn(Box::new(Fails {
            started,
            release: wait,
        })));
    settings.authentication.username.push_str("user");
    settings.authentication.token.push_str("token");
    settings.authentication.save().unwrap();
    ready.recv_timeout(Duration::from_secs(3)).unwrap();
    desktop.settings = Some(settings);
    desktop.settings_open = true;
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Back to monitor").click();
    harness.run();
    release.send(()).unwrap();
    let ctx = egui::Context::default();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while harness
        .state()
        .settings
        .as_ref()
        .unwrap()
        .authentication
        .busy()
    {
        harness.state_mut().tick(&ctx, 0);
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    harness.run();
    assert_eq!(monitor.borrow().refreshes, 0);
    assert!(
        harness
            .query_by_label("Unable to access the secure credential store. Try again.")
            .is_some()
    );
}

#[test]
fn committed_preferences_filter_activity_without_replay_or_extra_refresh() {
    use rusty_jenkins_tray::notifications::{NotificationKind, NotificationSettings};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    let ctx = egui::Context::default();
    let report = |number| {
        let mut value = update(0);
        value
            .report
            .jobs
            .values_mut()
            .next()
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .last_build
            .as_mut()
            .unwrap()
            .number = number;
        value
    };
    monitor.borrow_mut().updates = vec![report(42)];
    desktop.tick(&ctx, 0);
    assert!(desktop.activity.is_empty());
    monitor.borrow_mut().updates = vec![report(43)];
    desktop.tick(&ctx, 125);
    assert_eq!(desktop.activity.len(), 1);
    assert_eq!(desktop.activity[0].kind, NotificationKind::StillFailing);
    desktop
        .settings
        .as_mut()
        .unwrap()
        .set_notifications(NotificationSettings {
            enabled: false,
            ..Default::default()
        })
        .unwrap();
    desktop.settings_changed(&ctx);
    assert_eq!(monitor.borrow().refreshes, 0);
    monitor.borrow_mut().updates = vec![report(44)];
    desktop.tick(&ctx, 250);
    assert_eq!(desktop.activity.len(), 1);
    desktop
        .settings
        .as_mut()
        .unwrap()
        .set_notifications(NotificationSettings::default())
        .unwrap();
    desktop.settings_changed(&ctx);
    monitor.borrow_mut().updates = vec![report(44)];
    desktop.tick(&ctx, 375);
    assert_eq!(desktop.activity.len(), 1);
    for number in 45..=150 {
        monitor.borrow_mut().updates = vec![report(number)];
        desktop.tick(&ctx, 500);
    }
    assert_eq!(desktop.activity.len(), 100);
    assert_eq!(desktop.activity.front().unwrap().build_number, 51);
    assert_eq!(desktop.activity.back().unwrap().build_number, 150);
    let mut harness = Harness::builder()
        .with_size([960.0, 1200.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Clear activity").scroll_to_me();
    harness.run();
    harness.get_by_label("Clear activity").click();
    harness.run();
    assert!(harness.state().activity.is_empty());
    monitor.borrow_mut().updates = vec![report(150)];
    harness.state_mut().tick(&ctx, 625);
    assert!(harness.state().activity.is_empty());
}

#[test]
fn activity_respects_acknowledgements_and_superseded_stale_cancelled_reports() {
    let (mut desktop, monitor, _) = setup(config());
    let ctx = egui::Context::default();
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 0);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Acknowledge project").click();
    harness.run();
    let report = |number, id| {
        let mut report = update(id);
        report
            .report
            .jobs
            .values_mut()
            .next()
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .last_build
            .as_mut()
            .unwrap()
            .number = number;
        report
    };
    monitor.borrow_mut().updates = vec![report(43, 0)];
    harness.state_mut().tick(&ctx, 125);
    assert!(harness.state().activity.is_empty());
    harness.get_by_label("Clear acknowledgement").click();
    harness.run();
    harness.state_mut().action(Action::Refresh, &ctx);
    monitor.borrow_mut().updates = vec![report(44, 0)];
    harness.state_mut().tick(&ctx, 250);
    assert!(harness.state().activity.is_empty());
    let mut stale = report(44, 1);
    stale.report.jobs.values_mut().next().unwrap().error =
        Some(rusty_jenkins_tray::polling::PollError::Read(
            rusty_jenkins_tray::jenkins::ReadError::Transport,
        ));
    monitor.borrow_mut().updates = vec![stale];
    harness.state_mut().tick(&ctx, 375);
    assert!(harness.state().activity.is_empty());
    let mut cancelled = report(45, 1);
    cancelled.report.cancelled = true;
    monitor.borrow_mut().updates = vec![cancelled];
    harness.state_mut().tick(&ctx, 500);
    assert!(harness.state().activity.is_empty());
    monitor.borrow_mut().updates = vec![report(46, 1)];
    harness.state_mut().tick(&ctx, 625);
    assert_eq!(harness.state().activity.len(), 1);
    assert_eq!(harness.state().activity[0].build_number, 46);
}

#[test]
fn failed_preference_save_keeps_the_desktop_policy_committed() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    desktop.settings_open = true;
    monitor.borrow_mut().updates = vec![update(0)];
    let ctx = egui::Context::default();
    desktop.tick(&ctx, 0);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let mut harness = Harness::builder()
        .with_size([960.0, 1200.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Notifications").click_accesskit();
    harness.run();
    harness.get_by_label("Record build activity").scroll_to_me();
    harness.run();
    harness.get_by_label("Record build activity").click();
    harness.run();
    assert!(harness.state().configuration.notifications().enabled);
    assert!(
        harness
            .state()
            .settings
            .as_ref()
            .unwrap()
            .notification_error
            .is_some()
    );
    let mut next = update(0);
    next.report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .number = 43;
    monitor.borrow_mut().updates = vec![next];
    harness.state_mut().tick(&ctx, 125);
    assert_eq!(harness.state().activity.len(), 1);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn preference_widgets_apply_at_minimum_window_size_without_network_refresh() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    desktop.settings_open = true;
    let ctx = egui::Context::default();
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 0);
    let mut harness = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Notifications").click_accesskit();
    harness.run();
    harness.get_by_label("Record build activity").scroll_to_me();
    harness.run();
    assert!(harness.get_by_label("Record build activity").rect().max.y <= 420.0);
    harness.get_by_label("Record build activity").click();
    harness.run();
    assert!(!harness.state().configuration.notifications().enabled);
    assert_eq!(monitor.borrow().refreshes, 0);
    let report = |number| {
        let mut report = update(0);
        report
            .report
            .jobs
            .values_mut()
            .next()
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .last_build
            .as_mut()
            .unwrap()
            .number = number;
        report
    };
    monitor.borrow_mut().updates = vec![report(43)];
    harness.state_mut().tick(&ctx, 0);
    assert!(harness.state().activity.is_empty());
    harness.get_by_label("Record build activity").click();
    harness.run();
    assert!(harness.state().configuration.notifications().enabled);
    assert_eq!(monitor.borrow().refreshes, 0);
    monitor.borrow_mut().updates = vec![report(43)];
    harness.state_mut().tick(&ctx, 125);
    assert!(harness.state().activity.is_empty());
    monitor.borrow_mut().updates = vec![report(44)];
    harness.state_mut().tick(&ctx, 250);
    harness.get_by_label("Back to monitor").click();
    harness.run();
    harness
        .get_by_label("#44 · Build still failing")
        .scroll_to_me();
    harness.run();
    assert!(
        harness
            .get_by_label("#44 · Build still failing")
            .rect()
            .max
            .y
            <= 420.0
    );
    assert_eq!(harness.state().activity.len(), 1);
}

#[test]
fn loose_executable_rejects_a_required_bundle_before_reading_user_state() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .args(["--require-bundle", "--smoke"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr).unwrap().contains("bundle"));
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires macOS signing tools and native desktop; packages only fixture executable"]
fn signed_bundle_has_runtime_identity_and_runs_from_an_unrelated_directory() {
    use sha2::{Digest, Sha256};
    use std::{
        collections::BTreeMap,
        fs,
        path::{Path, PathBuf},
        process::{Command, Stdio},
        time::Instant,
    };
    fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(root: &Path, directory: &Path, output: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(root, &path, output);
                } else {
                    output.insert(
                        path.strip_prefix(root).unwrap().to_owned(),
                        Sha256::digest(fs::read(path).unwrap()).to_vec(),
                    );
                }
            }
        }
        let mut output = BTreeMap::new();
        walk(root, root, &mut output);
        output
    }
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("Rusty Jenkins Tray.app");
    let output = Command::new(env!("CARGO_BIN_EXE_bundle-app"))
        .arg(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .arg(&destination)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let info = Command::new("/usr/bin/plutil")
        .args(["-convert", "json", "-o", "-"])
        .arg(destination.join("Contents/Info.plist"))
        .output()
        .unwrap();
    assert!(info.status.success());
    let metadata: serde_json::Value = serde_json::from_slice(&info.stdout).unwrap();
    assert_eq!(
        metadata["CFBundleIdentifier"],
        rusty_jenkins_tray::bundle::APP_ID
    );
    assert_eq!(metadata["CFBundleExecutable"], "rusty-jenkins-tray");
    assert_eq!(
        metadata["CFBundleShortVersionString"],
        rusty_jenkins_tray::bundle::numeric_version(env!("CARGO_PKG_VERSION")).unwrap()
    );
    assert!(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(&destination)
            .output()
            .unwrap()
            .status
            .success()
    );
    let before = snapshot(&destination);
    let archive = directory.path().join("development.zip");
    assert!(
        Command::new("/usr/bin/ditto")
            .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
            .arg(&destination)
            .arg(&archive)
            .status()
            .unwrap()
            .success()
    );
    let restored = directory.path().join("restored");
    package_native::inspect(
        &archive,
        if cfg!(target_arch = "aarch64") {
            rusty_jenkins_tray::release::Target::MacArm64
        } else {
            rusty_jenkins_tray::release::Target::MacX64
        },
    );
    assert!(
        Command::new("/usr/bin/ditto")
            .args(["-x", "-k"])
            .arg(&archive)
            .arg(&restored)
            .status()
            .unwrap()
            .success()
    );
    let restored_app = restored.join("Rusty Jenkins Tray.app");
    assert_eq!(snapshot(&restored_app), before);
    assert!(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(&restored_app)
            .output()
            .unwrap()
            .status
            .success()
    );
    let prepared = package_native::verified(
        &archive,
        if cfg!(target_arch = "aarch64") {
            rusty_jenkins_tray::release::Target::MacArm64
        } else {
            rusty_jenkins_tray::release::Target::MacX64
        },
    )
    .prepare_package(
        &mut fs::File::open(&archive).unwrap(),
        &mut || 1500,
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    let restored_app = prepared.path().to_owned();
    assert_eq!(snapshot(&restored_app), before);
    assert!(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(&restored_app)
            .output()
            .unwrap()
            .status
            .success()
    );
    let executable = restored_app.join("Contents/MacOS/rusty-jenkins-tray");
    let captures = directory.path().join("captures");
    let mut child = Command::new(&executable)
        .args([
            "--smoke",
            "--background",
            "--require-bundle",
            "--smoke-output",
        ])
        .arg(&captures)
        .current_dir(directory.path())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("signed bundle smoke timed out");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success());
    let light = fs::read(captures.join("desktop-smoke-light.png")).unwrap();
    let dark = fs::read(captures.join("desktop-smoke-dark.png")).unwrap();
    assert!(!light.is_empty());
    assert_ne!(light, dark);
    let window_probe = directory.path().join("window-probe");
    let compile = Command::new("/usr/bin/swiftc")
        .arg("-module-cache-path")
        .arg(directory.path().join("swift-cache"))
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/support/macos_preview_window.swift"
        ))
        .arg("-o")
        .arg(&window_probe)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let preview_dir = directory.path().join("preview");
    fs::create_dir(&preview_dir).unwrap();
    let mut preview = OwnedChild(
        Command::new(&executable)
            .args(["--preview-tray", "--background", "--require-bundle"])
            .current_dir(&preview_dir)
            .spawn()
            .unwrap(),
    );
    let mut probe = OwnedChild(
        Command::new(&window_probe)
            .arg(preview.0.id().to_string())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        assert_eq!(
            preview.0.try_wait().unwrap(),
            None,
            "bundled tray preview exited without an explicit quit"
        );
        assert!(
            fs::read_dir(&preview_dir).unwrap().next().is_none(),
            "bundled tray preview wrote files in its working directory"
        );
        if let Some(status) = probe.0.try_wait().unwrap() {
            assert!(status.success(), "WindowServer visibility check failed");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "WindowServer visibility check timed out"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    drop(preview);
    assert_eq!(snapshot(&destination), before);
    assert_eq!(snapshot(&restored_app), before);
    let policy =
        rusty_jenkins_tray::release::publisher::PublisherPolicy::macos("ABCDE12345").unwrap();
    assert_eq!(
        prepared
            .verify_publisher(
                Some(&policy),
                &mut || 1500,
                &std::sync::atomic::AtomicBool::new(false)
            )
            .unwrap_err(),
        rusty_jenkins_tray::release::publisher::PublisherError::Untrusted
    );
    assert!(!restored_app.exists());
    assert_eq!(snapshot(&destination), before);
    let tampered = package_native::verified(
        &archive,
        if cfg!(target_arch = "aarch64") {
            rusty_jenkins_tray::release::Target::MacArm64
        } else {
            rusty_jenkins_tray::release::Target::MacX64
        },
    )
    .prepare_package(
        &mut fs::File::open(&archive).unwrap(),
        &mut || 1500,
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    let tampered_path = tampered.path().to_owned();
    fs::write(
        tampered_path.join("Contents/Info.plist"),
        b"tampered after preparation",
    )
    .unwrap();
    assert_eq!(
        tampered
            .verify_publisher(
                Some(&policy),
                &mut || 1500,
                &std::sync::atomic::AtomicBool::new(false)
            )
            .unwrap_err(),
        rusty_jenkins_tray::release::publisher::PublisherError::Untrusted
    );
    assert!(!tampered_path.exists());
    assert_eq!(snapshot(&destination), before);
}

type NavigationHarness = Harness<'static, (Desktop, Vec<String>)>;

fn navigation_harness() -> NavigationHarness {
    navigation_harness_with(|_, _| {})
}

fn navigation_harness_with(
    before_show: impl FnMut(&mut Desktop, &egui::Context) + 'static,
) -> NavigationHarness {
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    navigation_harness_for_desktop(desktop, before_show)
}

fn navigation_harness_for_desktop(
    desktop: Desktop,
    mut before_show: impl FnMut(&mut Desktop, &egui::Context) + 'static,
) -> NavigationHarness {
    Harness::builder().with_step_dt(1.0 / 60.0).build_ui_state(
        move |ui, state: &mut (Desktop, Vec<String>)| {
            before_show(&mut state.0, ui.ctx());
            state.0.show(ui);
            ui.ctx().output_mut(|output| {
                for command in &output.commands {
                    if let egui::OutputCommand::OpenUrl(url) = command {
                        state.1.push(url.url.clone());
                    }
                }
            });
        },
        (desktop, Vec::new()),
    )
}
#[test]
fn browser_buttons_emit_validated_destinations_and_disable_missing_builds() {
    let mut h = navigation_harness();
    h.get_by_label("Open project").click_accesskit();
    h.run();
    assert_eq!(h.state().1.last().unwrap(), "https://ci.example/job/api/");
    h.get_by_label("Open console").click_accesskit();
    h.run();
    assert_eq!(
        h.state().1.last().unwrap(),
        "https://ci.example/job/api/42/console"
    );
    h.state_mut()
        .0
        .report
        .as_mut()
        .unwrap()
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot = None;
    h.run();
    assert!(
        h.get_by_label("Open console")
            .accesskit_node()
            .is_disabled()
    );
    assert!(h.query_by_label("Open project").is_some());
    let report = h.state_mut().0.report.as_mut().unwrap();
    let (mut key, view) = report.jobs.pop_first().unwrap();
    key.relative_url = "https://evil.example/".into();
    report.jobs.insert(key, view);
    h.run();
    assert!(
        h.get_by_label("Open project")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        h.get_by_label("Open console")
            .accesskit_node()
            .is_disabled()
    );
}
#[test]
fn title_double_click_navigates_using_raw_status_even_after_acknowledgement() {
    let mut h = navigation_harness();
    h.get_by_label("Acknowledge project").click();
    h.run();
    h.run_steps(30);
    h.get_by_label("Platform / API").click();
    h.run();
    assert!(h.state().1.is_empty());
    h.get_by_label("Platform / API").click();
    h.run();
    assert_eq!(
        h.state().1.last().unwrap(),
        "https://ci.example/job/api/42/console"
    );
}

#[test]
fn title_shortcut_opens_healthy_project_and_rejects_invalid_destination() {
    for compact in [false, true] {
        let mut h = navigation_harness();
        if compact {
            h.get_by_label("Compact").click_accesskit();
            h.run();
            h.get_by_label("Platform / API").focus();
            h.run();
            h.key_press(egui::Key::Enter);
            h.run();
            assert!(h.query_by_label("Open project").is_some());
            assert!(h.state().1.is_empty());
        }
        h.state_mut()
            .0
            .report
            .as_mut()
            .unwrap()
            .jobs
            .values_mut()
            .next()
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .color = "blue".into();
        h.run();
        for _ in 0..2 {
            h.get_by_label("Platform / API").click();
            h.run();
        }
        assert_eq!(h.state().1, ["https://ci.example/job/api/"]);
        h.state_mut().1.clear();
        let report = h.state_mut().0.report.as_mut().unwrap();
        let (mut key, view) = report.jobs.pop_first().unwrap();
        key.relative_url = "../escape/".into();
        report.jobs.insert(key, view);
        h.run();
        h.run_steps(30);
        for _ in 0..2 {
            h.get_by_label("Platform / API").click();
            h.run();
        }
        assert!(h.state().1.is_empty());
    }
}

struct GatedBuild {
    entered: std::sync::mpsc::Sender<rusty_jenkins_tray::polling::JobKey>,
    release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    result: Result<(), rusty_jenkins_tray::desktop::builds::BuildError>,
}
impl rusty_jenkins_tray::desktop::builds::BuildSource for GatedBuild {
    fn cancel_queue(
        &self,
        key: &JobKey,
        id: u64,
    ) -> Result<(), rusty_jenkins_tray::desktop::builds::BuildError> {
        self.abort(key, id)
    }
    fn abort(
        &self,
        key: &JobKey,
        _: u64,
    ) -> Result<(), rusty_jenkins_tray::desktop::builds::BuildError> {
        self.trigger(key)
    }
    fn trigger(
        &self,
        key: &rusty_jenkins_tray::polling::JobKey,
    ) -> Result<(), rusty_jenkins_tray::desktop::builds::BuildError> {
        self.entered.send(key.clone()).unwrap();
        self.release.lock().unwrap().recv().unwrap();
        self.result
    }
}
fn build_harness(
    result: Result<(), rusty_jenkins_tray::desktop::builds::BuildError>,
) -> (
    Harness<'static, Desktop>,
    Rc<RefCell<MonitorState>>,
    std::sync::mpsc::Receiver<JobKey>,
    std::sync::mpsc::Sender<()>,
) {
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    let (entered, started) = std::sync::mpsc::channel();
    let (release, wait) = std::sync::mpsc::channel();
    desktop.builds = Some(rusty_jenkins_tray::desktop::builds::BuildActions::new(
        std::sync::Arc::new(GatedBuild {
            entered,
            release: std::sync::Mutex::new(wait),
            result,
        }),
    ));
    let harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    (harness, monitor, started, release)
}
#[test]
fn run_build_widgets_disable_duplicates_refresh_after_acceptance_and_show_failures() {
    use rusty_jenkins_tray::{desktop::builds::BuildError, jenkins::TriggerError};
    for result in [Ok(()), Err(BuildError::Trigger(TriggerError::Uncertain))] {
        let (mut h, monitor, started, release) = build_harness(result);
        h.get_by_label("Run build").click_accesskit();
        h.run();
        let key = started.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(h.get_by_label("Run build").accesskit_node().is_disabled());
        assert!(h.query_by_label("Submitting build…").is_some());
        assert_eq!(
            h.state_mut().request_build(key.clone()),
            Err(BuildError::Busy)
        );
        h.state_mut()
            .action(Action::Hide, &egui::Context::default());
        h.state_mut()
            .action(Action::Cancel, &egui::Context::default());
        h.state_mut().tick(&egui::Context::default(), 125);
        assert_eq!(monitor.borrow().refreshes, 0);
        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while h.state().builds.as_ref().unwrap().pending_key().is_some() {
            assert!(std::time::Instant::now() < deadline);
            h.state_mut().tick(&egui::Context::default(), 250);
            std::thread::yield_now();
        }
        h.run();
        assert_eq!(monitor.borrow().refreshes, usize::from(result.is_ok()));
        let label = if result.is_ok() {
            "Build queued.".into()
        } else {
            BuildError::Trigger(TriggerError::Uncertain).to_string()
        };
        assert!(h.query_by_label(&label).is_some());
    }
}
#[test]
fn build_submission_keeps_quit_responsive_and_settings_do_not_retarget_results() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    h.state_mut().request_build(key.clone()).unwrap();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    h.state_mut()
        .configuration
        .clear_selected(&key.controller)
        .unwrap();
    h.state_mut().report.as_mut().unwrap().jobs.clear();
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    monitor.borrow_mut().finished = true;
    h.state_mut().tick(&egui::Context::default(), 125);
    assert!(!h.state().closed);
    assert_eq!(
        h.state_mut().request_build(key.clone()),
        Err(BuildError::Stopped)
    );
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while !h.state().closed {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 250);
        std::thread::yield_now();
    }
    assert_eq!(h.state().builds.as_ref().unwrap().last, Some((key, Ok(()))));
    assert_eq!(monitor.borrow().refreshes, 0);
    h.run();
    assert!(h.query_by_label("Build queued.").is_none());
    let (mut empty, _, _) = setup(config());
    assert_eq!(
        empty.request_build(update(0).report.jobs.pop_first().unwrap().0),
        Err(BuildError::Stopped)
    );
}

#[test]
fn run_build_supports_keyboard_activation() {
    let (mut h, _, started, release) = build_harness(Ok(()));
    h.get_by_label("Run build").focus();
    h.run();
    assert!(h.get_by_label("Run build").is_focused());
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    release.send(()).unwrap();
    h.state_mut().builds.as_mut().unwrap().join();
}

#[derive(Default)]
struct AlertState {
    permissions: Vec<bool>,
    messages: Vec<rusty_jenkins_tray::alerts::AlertMessage>,
    sounds: Vec<PathBuf>,
}
struct FakeAlerts(std::sync::Arc<std::sync::Mutex<AlertState>>);
impl rusty_jenkins_tray::alerts::AlertBackend for FakeAlerts {
    fn permission(
        &mut self,
        request: bool,
    ) -> Result<rusty_jenkins_tray::alerts::Permission, rusty_jenkins_tray::alerts::AlertError>
    {
        self.0.lock().unwrap().permissions.push(request);
        Ok(rusty_jenkins_tray::alerts::Permission::Granted)
    }
    fn send(
        &mut self,
        message: &rusty_jenkins_tray::alerts::AlertMessage,
    ) -> Result<(), rusty_jenkins_tray::alerts::AlertError> {
        self.0.lock().unwrap().messages.push(message.clone());
        Ok(())
    }
    fn play_sound(&mut self, path: &Path) -> Result<(), rusty_jenkins_tray::alerts::SoundError> {
        self.0.lock().unwrap().sounds.push(path.to_owned());
        if path.is_absolute() {
            Ok(())
        } else {
            Err(rusty_jenkins_tray::alerts::SoundError::Path)
        }
    }
}
#[test]
fn native_alerts_follow_accepted_filtered_events_while_hidden_without_replay() {
    use rusty_jenkins_tray::alerts::{AlertService, DeliverySettings};
    let (mut desktop, monitor, _) = setup(config());
    let state = std::sync::Arc::new(std::sync::Mutex::new(AlertState::default()));
    desktop.alerts = Some(AlertService::spawn(Box::new(FakeAlerts(state.clone()))));
    let ctx = egui::Context::default();
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 0);
    desktop.action(Action::Hide, &ctx);
    let mut next = update(0);
    next.report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .number = 43;
    monitor.borrow_mut().updates = vec![next.clone()];
    desktop.tick(&ctx, 125);
    assert_eq!(desktop.activity.len(), 1);
    assert!(state.lock().unwrap().messages.is_empty());
    desktop.configuration.set_delivery(DeliverySettings {
        enabled: true,
        sound: true,
    });
    monitor.borrow_mut().updates = vec![next.clone()];
    desktop.tick(&ctx, 250);
    assert!(state.lock().unwrap().messages.is_empty());
    next.report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .number = 44;
    monitor.borrow_mut().updates = vec![next.clone()];
    desktop.tick(&ctx, 375);
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while state.lock().unwrap().messages.is_empty() {
        assert!(std::time::Instant::now() < deadline);
        desktop.tick(&ctx, 500);
        std::thread::yield_now();
    }
    {
        let s = state.lock().unwrap();
        assert_eq!(s.messages.len(), 1);
        assert!(s.messages[0].body.contains("#44"));
        assert!(s.messages[0].sound);
        assert_eq!(s.permissions, vec![false]);
    }
    // Old worker revision and unchanged snapshots do not submit again.
    next.request_id = 99;
    monitor.borrow_mut().updates = vec![next];
    desktop.tick(&ctx, 625);
    desktop.alerts.as_mut().unwrap().stop();
    desktop.alerts.as_mut().unwrap().join().unwrap();
    assert_eq!(state.lock().unwrap().messages.len(), 1);
}
#[test]
fn simultaneous_regressions_share_a_native_alert_but_keep_individual_activity() {
    use rusty_jenkins_tray::alerts::{AlertService, DeliverySettings};
    let (mut desktop, monitor, _) = setup(config());
    desktop.configuration.set_delivery(DeliverySettings {
        enabled: true,
        sound: true,
    });
    let state = std::sync::Arc::new(std::sync::Mutex::new(AlertState::default()));
    desktop.alerts = Some(AlertService::spawn(Box::new(FakeAlerts(state.clone()))));
    let ctx = egui::Context::default();
    desktop.action(Action::Hide, &ctx);

    for number in [1, 2] {
        let mut refresh = update(0);
        let (key, prototype) = refresh.report.jobs.pop_first().unwrap();
        for (index, name) in ["API", "Build", "Console", "Recovery"]
            .into_iter()
            .enumerate()
        {
            let mut view = prototype.clone();
            view.path = vec![name.into()];
            set_alert_build(&mut view, name, number, (index == 3) == (number == 2));
            let mut key = key.clone();
            key.relative_url = format!("job/{index}/");
            refresh.report.jobs.insert(key, view);
        }
        monitor.borrow_mut().updates.push(refresh);
        desktop.tick(&ctx, number * 125);
    }
    finish_queued_alerts(&mut desktop, &ctx);
    let state = state.lock().unwrap();
    assert_eq!(state.messages.len(), 2);
    assert_eq!(state.messages[0].title, "3 builds regressed");
    assert_eq!(
        state.messages[0].body,
        "Production CI · #2 · API | Production CI · #2 · Build · +1 more"
    );
    assert!(state.messages[0].sound);
    assert_eq!(state.messages[1].title, "Build fixed");
    assert_eq!(desktop.activity.len(), 4);
}

fn set_alert_build(view: &mut JobView, name: &str, number: u64, successful: bool) {
    let (color, result) = if successful {
        ("blue", "SUCCESS")
    } else {
        ("red", "FAILURE")
    };
    view.snapshot = Some(
        serde_json::from_value(serde_json::json!({
            "name": name,
            "color": color,
            "lastBuild": {"number": number, "building": false, "result": result}
        }))
        .unwrap(),
    );
}

fn finish_queued_alerts(desktop: &mut Desktop, ctx: &egui::Context) {
    // The permission check completes after the earlier commands.
    desktop.alerts.as_mut().unwrap().check().unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while desktop.alerts.as_ref().unwrap().management_pending() {
        assert!(std::time::Instant::now() < deadline);
        desktop.tick(ctx, 375);
        std::thread::yield_now();
    }
}

#[test]
fn regression_groups_keep_job_leaves_and_exclude_filtered_or_repeated_observations() {
    use rusty_jenkins_tray::alerts::{AlertService, DeliverySettings, SoundKind};
    let directory = tempfile::tempdir().unwrap();
    let sound = directory.path().join("failed.wav");
    let mut configuration = config();
    configuration.set_delivery(DeliverySettings {
        enabled: true,
        sound: true,
    });
    configuration
        .set_custom_sound(SoundKind::Failed, sound.to_str().unwrap())
        .unwrap();
    let (mut desktop, monitor, _) = setup(configuration);
    let state = std::sync::Arc::new(std::sync::Mutex::new(AlertState::default()));
    desktop.alerts = Some(AlertService::spawn(Box::new(FakeAlerts(state.clone()))));
    let ctx = egui::Context::default();
    let mut baseline = update(0);
    let (key, prototype) = baseline.report.jobs.pop_first().unwrap();
    let names = [
        "API 🔧",
        "Worker <&>",
        "Acknowledged",
        "Stale",
        "Next refresh",
    ];
    for (index, name) in names.into_iter().enumerate() {
        let mut view = prototype.clone();
        view.path = vec!["親".repeat(100), name.into()];
        set_alert_build(&mut view, name, 1, true);
        baseline.report.jobs.insert(
            JobKey {
                relative_url: format!("job/{index}/"),
                ..key.clone()
            },
            view,
        );
    }
    monitor.borrow_mut().updates.push(baseline.clone());
    desktop.tick(&ctx, 0);
    assert!(
        desktop
            .acknowledge_project(
                &JobKey {
                    relative_url: "job/2/".into(),
                    ..key.clone()
                },
                true
            )
            .unwrap()
    );

    let mut grouped = baseline;
    for (view, name) in grouped.report.jobs.values_mut().zip(names).take(4) {
        set_alert_build(view, name, 2, false);
    }
    grouped.report.jobs.values_mut().nth(3).unwrap().error =
        Some(rusty_jenkins_tray::polling::PollError::Read(
            rusty_jenkins_tray::jenkins::ReadError::Transport,
        ));
    let mut later = grouped.clone();
    let leaf = later.report.jobs.values_mut().last().unwrap();
    set_alert_build(leaf, "Next refresh", 2, false);
    monitor.borrow_mut().updates = vec![grouped.clone(), grouped, later];
    desktop.tick(&ctx, 125);
    finish_queued_alerts(&mut desktop, &ctx);

    let state = state.lock().unwrap();
    assert_eq!(state.messages.len(), 2);
    assert_eq!(state.messages[0].title, "2 builds regressed");
    let body = &state.messages[0].body;
    assert!(
        body.contains("API 🔧") && body.contains("Worker <&>"),
        "{body}"
    );
    assert_eq!(body.matches("#2").count(), 2);
    assert!(body.chars().count() <= 240 && !body.contains("more"));
    let xml = rusty_jenkins_tray::alerts::toast_xml(&state.messages[0]);
    assert!(xml.contains("Worker &lt;&amp;&gt;"));
    assert_eq!(state.messages[1].title, "Build regressed");
    assert!(state.messages.iter().all(|message| !message.sound));
    assert_eq!(state.sounds, [sound.clone(), sound]);
    assert_eq!(desktop.activity.len(), 3);
}

#[test]
fn permission_controls_are_explicit_and_delivery_only_saves_do_not_refresh() {
    use rusty_jenkins_tray::alerts::AlertService;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut desktop, monitor, _) = setup(Configuration::default());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    desktop.settings_open = true;
    let state = std::sync::Arc::new(std::sync::Mutex::new(AlertState::default()));
    desktop.alerts = Some(AlertService::spawn(Box::new(FakeAlerts(state.clone()))));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000., 1700.))
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(state.lock().unwrap().permissions.is_empty());
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    h.get_by_label("Show desktop alerts").click();
    h.run();
    assert_eq!(monitor.borrow().refreshes, 0);
    assert!(h.state().configuration.delivery().enabled);
    h.get_by_label("Check notification permission")
        .click_accesskit();
    h.run();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while h.state().alerts.as_ref().unwrap().management_pending() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 0);
        std::thread::yield_now();
    }
    h.run();
    assert!(
        h.query_by_label("Notification permission: granted")
            .is_some()
    );
    h.get_by_label("Allow notifications").click_accesskit();
    h.run();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while h.state().alerts.as_ref().unwrap().management_pending() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 0);
        std::thread::yield_now();
    }
    h.run();
    h.get_by_label("Send test alert").click_accesskit();
    h.run();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while state.lock().unwrap().messages.is_empty() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert!(state.lock().unwrap().permissions.contains(&true));
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    monitor.borrow_mut().finished = true;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while !h.state().closed {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 0);
        std::thread::yield_now();
    }
}

#[test]
fn native_delivery_errors_remain_visible_and_acknowledgement_invalidates_backlog() {
    use rusty_jenkins_tray::alerts::{AlertError, AlertService};
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    let state = std::sync::Arc::new(std::sync::Mutex::new(AlertState::default()));
    let mut alerts = AlertService::spawn(Box::new(FakeAlerts(state)));
    alerts.error = Some(AlertError::Native);
    desktop.alerts = Some(alerts);
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(h.query_by_label(&AlertError::Native.to_string()).is_some());
    h.get_by_label("Acknowledge project").click();
    h.run();
    assert!(h.state().status().result == BuildResult::Successful);
}

fn detail_update() -> WorkerUpdate {
    let mut report = update(0);
    report.report.jobs.values_mut().next().unwrap().snapshot=Some(serde_json::from_value(serde_json::json!({"name":"API","color":"red","lastBuild":{"number":42,"result":"FAILURE","building":false,"timestamp":1700000000000_u64,"duration":65000,"estimatedDuration":-1,"description":"<b>Release candidate</b>","actions":[{"causes":[{"shortDescription":"Started by Alice"}]}],"culprits":[{"fullName":"Alice"}]},"lastSuccessfulBuild":{"number":40,"timestamp":0},"lastFailedBuild":{"number":42,"timestamp":1700000000000_u64}})).unwrap());
    report
}
#[test]
fn job_details_show_history_and_support_keyboard_disclosure_without_refresh() {
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates = vec![detail_update()];
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000., 1100.))
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(
        h.query_by_label("Last success · #40 · 1970-01-01 00:00:00 UTC")
            .is_some()
    );
    assert!(
        h.query_by_label("Last failure · #42 · 2023-11-14 22:13:20 UTC")
            .is_some()
    );
    assert!(
        h.query_by_label("Description · <b>Release candidate</b>")
            .is_none()
    );
    h.get_by_label("Build details").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    for line in [
        "Description · <b>Release candidate</b>",
        "Cause · Started by Alice",
        "Jenkins culprit · Alice",
        "Estimate · Not available",
    ] {
        assert!(h.query_by_label(line).is_some(), "{line}");
    }
    assert_eq!(monitor.borrow().refreshes, 0);
    h.get_by_label("Acknowledge project").click();
    h.run();
    assert!(h.query_by_label("Result · FAILURE").is_some());
}
#[test]
fn detail_disclosure_is_independent_per_job_and_stale_details_are_retained() {
    let (mut desktop, monitor, _) = setup(config());
    let mut report = detail_update();
    let (mut key, mut second) = report
        .report
        .jobs
        .first_key_value()
        .map(|(k, v)| (k.clone(), v.clone()))
        .unwrap();
    key.relative_url = "job/worker/".into();
    second.path = vec!["Worker".into()];
    second
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .description = Some("Worker description".into());
    second.error = Some(rusty_jenkins_tray::polling::PollError::Read(
        rusty_jenkins_tray::jenkins::ReadError::Transport,
    ));
    report.report.jobs.insert(key, second);
    monitor.borrow_mut().updates = vec![report];
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000., 1500.))
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_all_by_label("Build details").next().unwrap().click();
    h.run();
    assert!(
        h.query_by_label("Description · <b>Release candidate</b>")
            .is_some()
    );
    assert!(
        h.query_by_label("Description · Worker description")
            .is_none()
    );
    h.get_all_by_label("Build details").nth(1).unwrap().click();
    h.run();
    assert!(
        h.query_by_label("Description · Worker description")
            .is_some()
    );
    assert!(
        h.query_by_label("Saved snapshot · the latest refresh failed.")
            .is_some()
    );
}

#[test]
fn history_culprits_remain_in_the_disclosure_in_both_layouts() {
    for compact in [false, true] {
        let (mut desktop, monitor, _) = setup(config());
        let mut report = detail_update();
        let view = report.report.jobs.values_mut().next().unwrap();
        view.snapshot = Some(serde_json::from_value(serde_json::json!({
            "name": "API", "color": "red_anime",
            "lastBuild": {"number": 43, "building": true, "culprits": [{"fullName": "Alice"}]},
            "lastSuccessfulBuild": {"number": 40, "timestamp": 0, "culprits": [{"fullName": "Mina"}]},
            "lastFailedBuild": {"number": 42, "timestamp": 1700000000000_u64, "culprits": [{"fullName": "Sam"}]}
        })).unwrap());
        if compact {
            view.error = Some(rusty_jenkins_tray::polling::PollError::Read(
                rusty_jenkins_tray::jenkins::ReadError::Transport,
            ));
        }
        monitor.borrow_mut().updates = vec![report];
        desktop.tick(&egui::Context::default(), 0);
        let mut h = Harness::builder()
            .with_size([640.0, 1000.0])
            .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        if compact {
            h.get_by_label("Compact").click_accesskit();
            h.run();
            h.get_by_label("Platform / API").click_accesskit();
            h.run();
        }
        assert!(
            h.query_by_label("Last failure · #42 · 2023-11-14 22:13:20 UTC")
                .is_some()
        );
        assert!(
            h.query_by_label("Last failure #42 · Jenkins culprits")
                .is_none()
        );
        h.get_by_label("Build details").click_accesskit();
        h.run();
        for label in [
            "Build #43",
            "Jenkins culprit · Alice",
            "Last success #40 · Jenkins culprits",
            "Jenkins culprit · Mina",
            "Last failure #42 · Jenkins culprits",
            "Jenkins culprit · Sam",
        ] {
            assert!(h.query_by_label(label).is_some(), "{label}");
        }
        if compact {
            assert!(
                h.query_by_label("Saved snapshot · the latest refresh failed.")
                    .is_some()
            );
        }
        assert_eq!(monitor.borrow().refreshes, 0);
    }
}

#[test]
fn raw_status_tooltip_exposes_bounded_build_details() {
    for compact in [false, true] {
        let (mut desktop, monitor, _) = setup(config());
        monitor.borrow_mut().updates = vec![detail_update()];
        desktop.tick(&egui::Context::default(), 0);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1000., 1100.))
            .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        if compact {
            h.get_by_label("Compact").click_accesskit();
            h.run();
        }
        h.get_by_label("Failed").hover();
        h.run_steps(30);
        assert!(
            h.query_by_label_contains("Description · <b>Release candidate</b>")
                .is_some()
        );
    }
}

fn removal_desktop(path: &Path) -> (Desktop, Rc<RefCell<MonitorState>>, Rc<RefCell<TrayState>>) {
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, tray) = setup(config());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(path).unwrap());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    (desktop, monitor, tray)
}
#[test]
fn stop_monitoring_keyboard_saves_before_refresh_prunes_status_and_rejects_old_reports() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut desktop, monitor, tray) = removal_desktop(&path);
    let mut next = update(0);
    next.report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .number = 43;
    monitor.borrow_mut().updates = vec![next];
    desktop.tick(&egui::Context::default(), 125);
    assert_eq!(desktop.activity.len(), 1);
    let saved_path = path.clone();
    monitor.borrow_mut().verify_refresh = Some(Box::new(move |configuration| {
        let saved = rusty_jenkins_tray::config::ConfigStore::open(&saved_path).unwrap();
        assert_eq!(configuration, saved.config());
        assert!(
            saved.config().servers()["https://ci.example/"]
                .selected
                .is_empty()
        );
    }));
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Stop monitoring").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert!(h.state().report.as_ref().unwrap().jobs.is_empty());
    assert!(h.query_by_label("Stop monitoring").is_none());
    assert_eq!(h.state().status().result, BuildResult::Unknown);
    assert_eq!(h.state().activity.len(), 1);
    assert_eq!(monitor.borrow().refreshes, 1);
    monitor.borrow_mut().updates = vec![update(0)];
    h.state_mut().tick(&egui::Context::default(), 250);
    assert!(h.state().report.as_ref().unwrap().jobs.is_empty());
    assert_eq!(
        tray.borrow().frames.last().unwrap().0.result,
        BuildResult::Unknown
    );
    let key = update(0).report.jobs.pop_first().unwrap().0;
    assert_eq!(
        h.state_mut()
            .stop_monitoring(&key, &egui::Context::default()),
        Ok(false)
    );
    assert_eq!(monitor.borrow().refreshes, 1);
}
#[test]
fn stop_monitoring_save_failure_keeps_card_and_can_retry_while_refresh_failure_stays_explicit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (desktop, monitor, _) = removal_desktop(&path);
    let expected = desktop.configuration.clone();
    let raw = desktop.report.clone();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Stop monitoring").click_accesskit();
    h.run();
    assert_eq!(h.state().configuration, expected);
    assert_eq!(h.state().report, raw);
    assert_eq!(monitor.borrow().refreshes, 0);
    assert!(
        h.query_by_label_contains("Unable to stop monitoring.")
            .is_some()
    );
    assert!(h.query_by_label("Stop monitoring").is_some());
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, bytes).unwrap();
    monitor.borrow_mut().refresh_fail = true;
    h.get_by_label("Stop monitoring").click_accesskit();
    h.run();
    assert!(h.state().report.as_ref().unwrap().jobs.is_empty());
    assert!(h.state().removal_error.is_none());
    assert_eq!(h.state().error, Some(DesktopError::Worker));
    assert!(
        rusty_jenkins_tray::config::ConfigStore::open(&path)
            .unwrap()
            .config()
            .servers()["https://ci.example/"]
            .selected
            .is_empty()
    );
    monitor.borrow_mut().updates = vec![update(0)];
    h.state_mut().tick(&egui::Context::default(), 250);
    assert!(h.state().report.as_ref().unwrap().jobs.is_empty());
}
#[test]
fn stop_monitoring_is_disabled_without_storage_or_after_quit() {
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    let key = update(0).report.jobs.pop_first().unwrap().0;
    assert_eq!(
        desktop.stop_monitoring(&key, &egui::Context::default()),
        Ok(false)
    );
    let h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(
        h.get_by_label("Stop monitoring")
            .accesskit_node()
            .is_disabled()
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut desktop, _, _) = removal_desktop(&path);
    let bytes = std::fs::read(&path).unwrap();
    desktop.action(Action::Quit, &egui::Context::default());
    assert_eq!(
        desktop.stop_monitoring(&key, &egui::Context::default()),
        Ok(false)
    );
    let h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(
        h.get_by_label("Stop monitoring")
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn stop_monitoring_keeps_accepted_build_work_and_settings_can_reselect_silently() {
    use rusty_jenkins_tray::desktop::projects::{DiscoverySource, DiscoveryWorker, ProjectsError};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    h.run();
    let key = update(0).report.jobs.pop_first().unwrap().0;
    h.state_mut().request_build(key.clone()).unwrap();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    h.run();
    h.get_by_label("Stop monitoring").click_accesskit();
    h.run();
    assert!(h.state().report.as_ref().unwrap().jobs.is_empty());
    assert_eq!(h.state().builds.as_ref().unwrap().pending_key(), Some(&key));
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 125);
        std::thread::yield_now();
    }
    h.run();
    assert!(h.query_by_label("Build queued.").is_none());
    assert_eq!(
        h.state().builds.as_ref().unwrap().last,
        Some((key.clone(), Ok(())))
    );
    let project = DiscoveredJob {
        path: vec!["Platform".into(), "API".into()],
        job: JobEntry {
            name: "API".into(),
            url: format!("{}{}", key.controller, key.relative_url),
            class: None,
            color: None,
        },
    };
    struct Source(DiscoveredJob);
    impl DiscoverySource for Source {
        fn discover(
            &mut self,
            _: &str,
            _: &dyn Fn() -> bool,
        ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
            Ok(vec![self.0.clone()])
        }
    }
    let settings = h.state_mut().settings.as_mut().unwrap();
    settings.select(&key.controller);
    settings.attach_discovery(DiscoveryWorker::spawn(Box::new(Source(project))));
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while h.state().settings.as_ref().unwrap().loading {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 250);
        std::thread::yield_now();
    }
    h.state_mut().settings_open = true;
    h.set_size(egui::vec2(1000., 1500.));
    h.run();
    h.get_by_label("Platform / API").click();
    h.run();
    assert!(
        h.state().configuration.servers()[&key.controller]
            .selected
            .contains_key(&key.relative_url)
    );
    let mut baseline = update(monitor.borrow().refreshes as u64);
    baseline
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .number = 99;
    monitor.borrow_mut().updates = vec![baseline];
    h.state_mut().tick(&egui::Context::default(), 375);
    assert_eq!(h.state().activity.len(), 0);
    assert!(h.state().report.as_ref().unwrap().jobs.contains_key(&key));
}
#[test]
fn removal_invalidates_queued_alerts_without_sending_after_delayed_permission() {
    use rusty_jenkins_tray::alerts::{
        AlertBackend, AlertError, AlertMessage, AlertService, Permission,
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut desktop, _, _) = removal_desktop(&path);
    let key = update(0).report.jobs.pop_first().unwrap().0;
    let (entered, started) = std::sync::mpsc::channel();
    let (release, wait) = std::sync::mpsc::channel();
    let sends = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    struct Gate {
        entered: std::sync::mpsc::Sender<()>,
        wait: Option<std::sync::mpsc::Receiver<()>>,
        sends: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }
    impl AlertBackend for Gate {
        fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
            if let Some(wait) = self.wait.take() {
                self.entered.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(3)).unwrap();
            }
            Ok(Permission::Granted)
        }
        fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
            self.sends.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }
    }
    let mut alerts = AlertService::spawn(Box::new(Gate {
        entered,
        wait: Some(wait),
        sends: sends.clone(),
    }));
    alerts.submit(AlertMessage::test(false)).unwrap();
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    alerts.submit(AlertMessage::test(false)).unwrap();
    desktop.alerts = Some(alerts);
    assert_eq!(
        desktop.stop_monitoring(&key, &egui::Context::default()),
        Ok(true)
    );
    release.send(()).unwrap();
    desktop.alerts.as_mut().unwrap().check().unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while desktop.alerts.as_ref().unwrap().management_pending() {
        assert!(std::time::Instant::now() < deadline);
        desktop.tick(&egui::Context::default(), 125);
        std::thread::yield_now();
    }
    assert_eq!(sends.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[test]
fn refresh_interval_publishes_only_saved_value_and_preserves_session_policy() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut desktop, monitor, _) = removal_desktop(&path);
    let mut next = update(0);
    next.report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .number = 43;
    monitor.borrow_mut().updates = vec![next];
    desktop.tick(&egui::Context::default(), 125);
    assert_eq!(desktop.activity.len(), 1);
    let activity = desktop.activity.clone();
    let saved_path = path.clone();
    monitor.borrow_mut().verify_refresh = Some(Box::new(move |configuration| {
        assert_eq!(configuration.refresh_interval_seconds(), 31);
        assert_eq!(
            configuration,
            rusty_jenkins_tray::config::ConfigStore::open(&saved_path)
                .unwrap()
                .config()
        );
    }));
    let mut h = Harness::builder()
        .with_size([1100., 1800.])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Acknowledge project").click();
    h.run();
    let old = h.state().configuration.clone();
    h.get_by_label("Settings").click();
    h.run();
    h.get_by_label("General").click_accesskit();
    h.run();
    h.state_mut().settings.as_mut().unwrap().refresh_interval = "0".into();
    h.run();
    h.get_by_label("Save refresh interval").click();
    h.run();
    assert_eq!(h.state().configuration, old);
    assert_eq!(monitor.borrow().refreshes, 0);
    let bytes = std::fs::read(&path).unwrap();
    let old_report = h.state().report.clone();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    h.state_mut().settings.as_mut().unwrap().refresh_interval = "31".into();
    h.run();
    h.get_by_label("Save refresh interval").click();
    h.run();
    assert_eq!(h.state().configuration, old);
    assert_eq!(h.state().report, old_report);
    assert_eq!(h.state().activity, activity);
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(h.state().status().result, BuildResult::Successful);
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, bytes).unwrap();
    let settings = h.state_mut().settings.as_mut().unwrap();
    // Publish simultaneous preferences as one saved configuration; an event change
    // must not accidentally classify the new interval as notification-only.
    settings
        .set_notifications(rusty_jenkins_tray::notifications::NotificationSettings {
            enabled: false,
            ..Default::default()
        })
        .unwrap();
    settings.refresh_interval = "31".into();
    h.run();
    h.get_by_label("Save refresh interval").click();
    h.run();
    assert_eq!(h.state().configuration.refresh_interval_seconds(), 31);
    assert_eq!(monitor.borrow().refreshes, 1);
    assert_eq!(h.state().status().result, BuildResult::Successful);
    assert_eq!(h.state().report.as_ref().unwrap().jobs.len(), 1);
    assert_eq!(h.state().activity, activity);
    h.get_by_label("Save refresh interval").click();
    h.run();
    assert_eq!(monitor.borrow().refreshes, 1);
}

#[test]
fn card_build_options_support_keyboard_save_without_refresh_and_clear_on_navigation_hide_removal() {
    use rusty_jenkins_tray::{
        credentials::{CredentialVault, build_options_identity},
        desktop::authentication::CommandWorker,
    };
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .options
        .attach(CommandWorker::spawn(Box::new(vault.clone())));
    let original = h.state().configuration.clone();
    let key = update(0).report.jobs.pop_first().unwrap().0;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = original.clone();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    h.run();
    h.get_by_label("Build options").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert!(h.state().builds.as_ref().unwrap().options.open);
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .options
        .token
        .push_str("job-secret");
    h.run();
    h.get_by_label("Save build options").click_accesskit();
    h.run();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().builds.as_ref().unwrap().options.busy() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 125);
        std::thread::yield_now();
    }
    h.run();
    assert_eq!(h.state().configuration, original);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(monitor.borrow().refreshes, 0);
    assert!(started.try_recv().is_err());
    assert_eq!(
        vault
            .load_build_options(
                &build_options_identity(&key.controller, &key.relative_url).unwrap()
            )
            .unwrap()
            .unwrap()
            .token(),
        "job-secret"
    );
    h.state_mut().request_build(key.clone()).unwrap();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 250);
        std::thread::yield_now();
    }
    assert_eq!(monitor.borrow().refreshes, 1);
    assert!(!h.state().builds.as_ref().unwrap().options.is_finished());
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .options
        .token
        .push_str("hidden-draft");
    h.state_mut()
        .action(Action::Hide, &egui::Context::default());
    assert!(!h.state().builds.as_ref().unwrap().options.open);
    assert!(h.state().builds.as_ref().unwrap().options.token.is_empty());
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .options
        .bind(key.clone());
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .options
        .token
        .push_str("navigation-draft");
    h.state_mut().settings_open = true;
    h.run();
    assert!(h.state().builds.as_ref().unwrap().options.token.is_empty());
    h.state_mut().settings_open = false;
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .options
        .bind(key.clone());
    h.state_mut()
        .stop_monitoring(&key, &egui::Context::default())
        .unwrap();
    assert!(!h.state().builds.as_ref().unwrap().options.open);
    assert!(
        vault
            .load_build_options(
                &build_options_identity(&key.controller, &key.relative_url).unwrap()
            )
            .unwrap()
            .is_some()
    );
}

#[test]
fn options_mutation_blocks_build_and_retarget_then_quit_waits_responsively() {
    use rusty_jenkins_tray::{
        credentials::{BuildOptions, CredentialError},
        desktop::{
            authentication::{CommandWorker, CredentialBackend},
            builds::BuildError,
        },
    };
    let (entered, started) = std::sync::mpsc::channel();
    let (release, wait) = std::sync::mpsc::channel();
    struct Backend {
        entered: std::sync::mpsc::Sender<String>,
        wait: std::sync::mpsc::Receiver<()>,
    }
    impl CredentialBackend<BuildOptions> for Backend {
        fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
            Ok(false)
        }
        fn save(&mut self, key: &str, _: &BuildOptions) -> Result<(), CredentialError> {
            self.entered.send(key.into()).unwrap();
            self.wait.recv_timeout(Duration::from_secs(3)).unwrap();
            Ok(())
        }
        fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
            Ok(())
        }
    }
    let (mut h, monitor, build_started, _) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    let editor = &mut h.state_mut().builds.as_mut().unwrap().options;
    editor.attach(CommandWorker::spawn(Box::new(Backend { entered, wait })));
    editor.bind(key.clone());
    editor.token.push_str("secret");
    editor.save().unwrap();
    let identity = started.recv_timeout(Duration::from_secs(2)).unwrap();
    let editor = &mut h.state_mut().builds.as_mut().unwrap().options;
    let mut other = key.clone();
    other.relative_url = "job/other/".into();
    assert!(!editor.bind(other));
    assert_eq!(
        h.state_mut().begin_cancel_queue(&key),
        Err(BuildError::Busy)
    );
    assert_eq!(h.state_mut().request_build(key), Err(BuildError::Busy));
    assert!(build_started.try_recv().is_err());
    monitor.borrow_mut().finished = true;
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    h.state_mut().tick(&egui::Context::default(), 125);
    assert!(!h.state().closed);
    assert!(h.state().builds.as_ref().unwrap().options.token.is_empty());
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !h.state().closed {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 250);
        std::thread::yield_now();
    }
    assert!(identity.contains("job/api/"));
    assert_eq!(monitor.borrow().joins, 1);
}

#[test]
fn closed_options_errors_remain_visible_and_panicked_options_worker_is_joined() {
    use rusty_jenkins_tray::{
        credentials::{BuildOptions, CredentialError},
        desktop::{
            authentication::{CommandWorker, CredentialBackend},
            build_options::OptionsError,
        },
    };
    let (mut h, monitor, _, _) = build_harness(Ok(()));
    h.state_mut().builds.as_mut().unwrap().options.error = Some(OptionsError::Storage);
    h.run();
    assert!(
        h.query_by_label(&OptionsError::Storage.to_string())
            .is_some()
    );
    struct Panics;
    impl CredentialBackend<BuildOptions> for Panics {
        fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
            panic!("fixture backend panic")
        }
        fn save(&mut self, _: &str, _: &BuildOptions) -> Result<(), CredentialError> {
            unreachable!()
        }
        fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
            unreachable!()
        }
    }
    let editor = &mut h.state_mut().builds.as_mut().unwrap().options;
    editor.attach(CommandWorker::spawn(Box::new(Panics)));
    editor.bind(update(0).report.jobs.pop_first().unwrap().0);
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while !h.state().builds.as_ref().unwrap().options.is_finished() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    h.state_mut().tick(&egui::Context::default(), 0);
    assert_eq!(
        h.state().builds.as_ref().unwrap().options.error,
        Some(OptionsError::Worker)
    );
    monitor.borrow_mut().finished = true;
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    h.state_mut().tick(&egui::Context::default(), 125);
    assert!(h.state().closed);
    assert_eq!(
        h.state().builds.as_ref().unwrap().options.error,
        Some(OptionsError::Worker)
    );
}

fn running_update(number: u64) -> WorkerUpdate {
    let mut report = update(0);
    let build = report
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap();
    build.building = Some(true);
    build.number = number;
    report
}

#[test]
fn running_build_estimate_uses_checked_time_and_hides_unreliable_observations() {
    let first_check = time::UtcDateTime::from_unix_timestamp(110).unwrap();
    let remaining = "Estimated remaining · 20 s";
    let boundary = "At estimated duration";
    let overrun = "Over estimate by 5 s";
    let mut running = running_update(42);
    running.checked_at = first_check;
    let build = running
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap();
    build.timestamp = Some(100_000);
    build.estimated_duration = Some(30_000);
    for dark in [false, true] {
        let (mut desktop, monitor, _) = setup(config());
        desktop.dark = dark;
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
        let ctx = h.ctx.clone();
        for (time, label) in [(110, remaining), (130, boundary), (135, overrun)] {
            let mut update = running.clone();
            update.checked_at = time::UtcDateTime::from_unix_timestamp(time).unwrap();
            monitor.borrow_mut().updates = vec![update];
            h.state_mut().tick(&ctx, 1_000);
            h.run();
            let estimate = h.get_by_label(label).rect();
            assert!(
                ctx.content_rect().contains_rect(estimate),
                "{label} at {estimate:?} outside {:?}",
                ctx.content_rect()
            );
            assert!(estimate.top() >= h.get_by_label("Last build #42").rect().top());
            h.state_mut().tick(&ctx, 10_000);
            h.run();
            assert!(h.query_by_label(label).is_some());
        }

        let mut cancelled = running.clone();
        cancelled.report.cancelled = true;
        let mut stale = running.clone();
        stale.report.jobs.values_mut().next().unwrap().error =
            Some(rusty_jenkins_tray::polling::PollError::Read(
                rusty_jenkins_tray::jenkins::ReadError::Transport,
            ));
        let mut future = running.clone();
        future.checked_at = time::UtcDateTime::from_unix_timestamp(95).unwrap();
        let mut rejected = vec![update(0), cancelled, stale, future];
        for (building, timestamp, estimate) in [
            (None, Some(100_000), Some(30_000)),
            (Some(true), None, Some(30_000)),
            (Some(true), Some(100_000), None),
            (Some(true), Some(100_000), Some(0)),
            (Some(true), Some(u64::MAX), Some(30_000)),
        ] {
            let mut incomplete = running.clone();
            let build = incomplete
                .report
                .jobs
                .values_mut()
                .next()
                .unwrap()
                .snapshot
                .as_mut()
                .unwrap()
                .last_build
                .as_mut()
                .unwrap();
            (build.building, build.timestamp, build.estimated_duration) =
                (building, timestamp, estimate);
            rejected.push(incomplete);
        }
        for update in rejected {
            monitor.borrow_mut().updates = vec![update];
            h.state_mut().tick(&ctx, 11_000);
            h.run();
            for label in ["Estimated remaining", boundary, "Over estimate"] {
                assert!(h.query_by_label_contains(label).is_none());
            }
        }
        monitor.borrow_mut().updates = vec![running.clone()];
        h.state_mut().tick(&ctx, 12_000);
        h.run();
        assert!(h.query_by_label(remaining).is_some());
        monitor.borrow_mut().fail = true;
        h.state_mut().tick(&ctx, 13_000);
        h.run();
        assert!(h.query_by_label(remaining).is_none());
    }
}

#[test]
fn abort_confirmation_captures_number_and_revalidates_changed_or_stale_reports() {
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    monitor.borrow_mut().updates = vec![running_update(42)];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.run();
    h.get_by_label("Abort build").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert!(h.query_by_label("Abort build #42?").is_some());
    assert!(h.get_by_label("Run build").accesskit_node().is_disabled());
    assert!(started.try_recv().is_err());
    monitor.borrow_mut().updates = vec![running_update(43)];
    h.state_mut().tick(&egui::Context::default(), 125);
    h.run();
    assert!(
        h.get_by_label("Confirm abort")
            .accesskit_node()
            .is_disabled()
    );
    assert!(h.query_by_label("Abort build #42?").is_some());
    assert_eq!(
        h.state_mut().confirm_abort(),
        Err(rusty_jenkins_tray::desktop::builds::BuildError::NotRunning)
    );
    assert!(started.try_recv().is_err());
    h.run();
    h.get_by_label("Abort build").click_accesskit();
    h.run();
    assert!(h.query_by_label("Abort build #43?").is_some());
    h.get_by_label("Cancel abort").click();
    h.run();
    assert!(started.try_recv().is_err());
    h.get_by_label("Abort build").click_accesskit();
    h.run();
    h.get_by_label("Confirm abort").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    assert_eq!(
        h.state().builds.as_ref().unwrap().pending_operation(),
        Some(rusty_jenkins_tray::desktop::builds::BuildOperation::Abort(
            43
        ))
    );
    assert!(
        h.query_by_label("Requesting abort for build #43…")
            .is_some()
    );
    assert!(h.get_by_label("Run build").accesskit_node().is_disabled());
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 250);
        std::thread::yield_now();
    }
    h.run();
    assert!(
        h.query_by_label("Abort request accepted for build #43. Check Jenkins for completion.")
            .is_some()
    );
    assert!(h.query_by_label("Build queued.").is_none());
    assert_eq!(monitor.borrow().refreshes, 1);
    assert_eq!(
        h.state()
            .report
            .as_ref()
            .unwrap()
            .jobs
            .values()
            .next()
            .unwrap()
            .snapshot
            .as_ref()
            .unwrap()
            .last_build
            .as_ref()
            .unwrap()
            .building,
        Some(true)
    );
}

#[test]
fn abort_admission_and_dismissal_never_dispatch_unobserved_stale_or_hidden_work() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let key = update(0).report.jobs.pop_first().unwrap().0;
    let (mut desktop, _, _) = setup(config());
    assert_eq!(desktop.begin_abort(&key), Err(BuildError::Stopped));
    assert_eq!(desktop.confirm_abort(), Err(BuildError::NotRunning));
    let (mut h, monitor, started, _release) = build_harness(Ok(()));
    assert_eq!(h.state_mut().begin_abort(&key), Err(BuildError::NotRunning));
    h.run();
    assert!(h.get_by_label("Abort build").accesskit_node().is_disabled());
    for mode in 0..3 {
        let mut report = running_update(42);
        match mode {
            0 => report.report.cancelled = true,
            1 => {
                report.report.jobs.values_mut().next().unwrap().error =
                    Some(rusty_jenkins_tray::polling::PollError::Read(
                        rusty_jenkins_tray::jenkins::ReadError::Transport,
                    ))
            }
            _ => {
                report
                    .report
                    .jobs
                    .values_mut()
                    .next()
                    .unwrap()
                    .snapshot
                    .as_mut()
                    .unwrap()
                    .last_build
                    .as_mut()
                    .unwrap()
                    .building = None
            }
        }
        monitor.borrow_mut().updates = vec![report];
        h.state_mut().tick(&egui::Context::default(), 125);
        h.run();
        assert!(h.get_by_label("Abort build").accesskit_node().is_disabled());
        assert_eq!(h.state_mut().begin_abort(&key), Err(BuildError::NotRunning));
    }
    monitor.borrow_mut().updates = vec![running_update(42)];
    h.state_mut().tick(&egui::Context::default(), 250);
    h.state_mut().begin_abort(&key).unwrap();
    h.run();
    h.get_by_label("Close window").click();
    h.run();
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::NotRunning));
    h.state_mut().begin_abort(&key).unwrap();
    h.state_mut()
        .action(Action::Hide, &egui::Context::default());
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::NotRunning));
    h.state_mut().begin_abort(&key).unwrap();
    h.state_mut().settings_open = true;
    h.run();
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::NotRunning));
    h.state_mut().settings_open = false;
    h.state_mut().begin_abort(&key).unwrap();
    h.state_mut()
        .configuration
        .clear_selected(&key.controller)
        .unwrap();
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::NotRunning));
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    assert_eq!(h.state_mut().begin_abort(&key), Err(BuildError::Stopped));
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::Stopped));
    assert!(started.try_recv().is_err());
}

#[test]
fn dispatched_abort_survives_report_changes_and_quit_without_queued_build_feedback() {
    use rusty_jenkins_tray::{
        desktop::builds::{BuildError, BuildOperation},
        jenkins::TriggerError,
    };
    for (result, quitting) in [
        (Ok(()), false),
        (Ok(()), true),
        (Err(BuildError::Trigger(TriggerError::Uncertain)), false),
    ] {
        let (mut h, monitor, started, release) = build_harness(result);
        let key = update(0).report.jobs.pop_first().unwrap().0;
        monitor.borrow_mut().updates = vec![running_update(42)];
        h.state_mut().tick(&egui::Context::default(), 0);
        h.state_mut().begin_abort(&key).unwrap();
        h.state_mut().confirm_abort().unwrap();
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(h.state_mut().begin_abort(&key), Err(BuildError::Busy));
        monitor.borrow_mut().updates = vec![running_update(43)];
        h.state_mut().tick(&egui::Context::default(), 125);
        h.run();
        assert!(
            h.query_by_label("Requesting abort for build #42…")
                .is_some()
        );
        if quitting {
            monitor.borrow_mut().finished = true;
            h.state_mut()
                .action(Action::Quit, &egui::Context::default());
            h.state_mut().tick(&egui::Context::default(), 250);
            assert!(!h.state().closed);
        }
        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while h.state().builds.as_ref().unwrap().pending_key().is_some() {
            assert!(std::time::Instant::now() < deadline);
            h.state_mut().tick(&egui::Context::default(), 375);
            std::thread::yield_now();
        }
        h.run();
        assert_eq!(
            h.state().builds.as_ref().unwrap().last_operation,
            Some(BuildOperation::Abort(42))
        );
        assert!(h.query_by_label("Build queued.").is_none());
        if quitting {
            assert!(h.state().closed);
            assert_eq!(monitor.borrow().refreshes, 0);
        } else if result.is_ok() {
            assert!(
                h.query_by_label(
                    "Abort request accepted for build #42. Check Jenkins for completion."
                )
                .is_some()
            );
            assert_eq!(monitor.borrow().refreshes, 1);
        } else {
            assert!(
                h.query_by_label_contains("Abort request for build #42:")
                    .is_some()
            );
            assert_eq!(monitor.borrow().refreshes, 0);
        }
    }
}

#[test]
fn abort_confirmation_cancels_on_durable_removal_and_disables_while_another_action_runs() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    monitor.borrow_mut().updates = vec![running_update(42)];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.state_mut().begin_abort(&key).unwrap();
    // Inject independently accepted work to test confirmation revalidation.
    let configuration = h.state().configuration.clone();
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .request(key.clone(), &configuration)
        .unwrap();
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    h.run();
    assert!(
        h.get_by_label("Confirm abort")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        h.query_by_label("Build actions are unavailable or busy.")
            .is_some()
    );
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 125);
        std::thread::yield_now();
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    h.state_mut()
        .stop_monitoring(&key, &egui::Context::default())
        .unwrap();
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::NotRunning));
    h.run();
    assert!(h.query_by_label("Confirm abort").is_none());
}

#[test]
fn abort_requires_a_report_and_keeps_long_confirmation_cancel_reachable() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, _, started, _) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    h.state_mut().report = None;
    assert_eq!(h.state_mut().begin_abort(&key), Err(BuildError::NotRunning));
    h.state_mut().report = Some(running_update(42).report);
    h.state_mut().begin_abort(&key).unwrap();
    h.state_mut().builds = None;
    h.run();
    assert!(
        h.get_by_label("Confirm abort")
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::Stopped));
    assert!(started.try_recv().is_err());
    let (mut h, _, started, _) = build_harness(Ok(()));
    let mut c = Configuration::default();
    let controller = c.add_server("https://ci.example/", "CI").unwrap();
    let relative = format!("job/{}/", "long-identity-".repeat(150));
    c.set_selected(
        &controller,
        &[DiscoveredJob {
            path: vec!["Long job".into()],
            job: JobEntry {
                name: "Long job".into(),
                url: format!("{controller}{relative}"),
                class: None,
                color: None,
            },
        }],
        true,
    )
    .unwrap();
    let key = JobKey {
        controller,
        relative_url: relative,
    };
    let mut report = running_update(42).report;
    let (_, view) = report.jobs.pop_first().unwrap();
    report.jobs.insert(key.clone(), view);
    h.state_mut().configuration = c;
    h.state_mut().report = Some(report);
    h.state_mut().begin_abort(&key).unwrap();
    h.set_size(egui::vec2(640., 420.));
    h.run();
    h.get_by_label("Cancel abort").scroll_to_me();
    h.run();
    h.get_by_label("Cancel abort").click();
    h.run();
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::NotRunning));
    assert!(started.try_recv().is_err());
}

#[test]
fn same_frame_navigation_hide_or_quit_takes_precedence_over_abort_confirmation() {
    for action in ["Settings", "About", "Hide to tray", "Quit"] {
        let (mut h, monitor, _started, release) = build_harness(Ok(()));
        let key = update(0).report.jobs.pop_first().unwrap().0;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
        store
            .update(|c| {
                *c = config();
                Ok(())
            })
            .unwrap();
        h.state_mut().settings =
            Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
        monitor.borrow_mut().updates = vec![running_update(42)];
        h.state_mut().tick(&egui::Context::default(), 0);
        h.state_mut().begin_abort(&key).unwrap();
        h.run();
        h.get_by_label(action).click_accesskit();
        h.get_by_label("Confirm abort").click_accesskit();
        h.run();
        match action {
            "Settings" => assert!(h.state().settings_open),
            "About" => assert!(h.query_by_label("Copy support report").is_some()),
            "Hide to tray" => assert!(!h.state().visible),
            _ => assert!(!h.state().builds.as_ref().unwrap().can_submit()),
        }
        assert!(h.query_by_label("Confirm abort").is_none());
        let dispatched = h.state().builds.as_ref().unwrap().pending_key().is_some();
        let _ = release.send(());
        assert!(
            !dispatched,
            "{action} must discard undispatched confirmation before a same-frame confirm can submit"
        );
    }
}

#[test]
fn failed_monitoring_cannot_confirm_an_abort_from_an_old_cached_running_snapshot() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, monitor, _started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    monitor.borrow_mut().updates = vec![running_update(42)];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.state_mut().begin_abort(&key).unwrap();
    monitor.borrow_mut().fail = true;
    h.state_mut().tick(&egui::Context::default(), 125);
    h.run();
    let disabled = h.get_by_label("Abort build").accesskit_node().is_disabled();
    let confirmed = h.state_mut().confirm_abort();
    let _ = release.send(());
    assert!(
        disabled,
        "failed monitoring must not enable abort from a cached snapshot"
    );
    assert_eq!(confirmed, Err(BuildError::NotRunning));
}

fn queued_update(number: u64) -> WorkerUpdate {
    let mut report = running_update(42);
    report
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .queue_item = Some(rusty_jenkins_tray::jenkins::QueueItem {
        id: Some(number),
        stuck: false,
        why: None,
        in_queue_since: Some(1_700_000_000_123),
    });
    report
}
#[test]
fn queue_and_abort_prompts_replace_each_other_and_queue_ids_are_validated_in_widgets() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, monitor, started, _) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    monitor.borrow_mut().updates = vec![queued_update(42)];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.state_mut().begin_abort(&key).unwrap();
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.run();
    assert!(h.query_by_label("Cancel queue item #42?").is_some());
    assert!(h.query_by_label("Confirm abort").is_none());
    assert_eq!(
        h.state_mut().request_build(key.clone()),
        Err(BuildError::Busy)
    );
    assert_eq!(h.state_mut().confirm_abort(), Err(BuildError::NotRunning));
    h.state_mut().begin_abort(&key).unwrap();
    h.run();
    assert!(h.query_by_label("Confirm cancellation").is_none());
    assert!(h.query_by_label("Abort build #42?").is_some());
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::NotQueued)
    );
    h.get_by_label("Cancel abort").click();
    h.run();
    for id in [0, i64::MAX as u64 + 1, u64::MAX] {
        monitor.borrow_mut().updates = vec![queued_update(id)];
        h.state_mut().tick(&egui::Context::default(), 125);
        h.run();
        assert!(
            h.get_by_label("Cancel queued build")
                .accesskit_node()
                .is_disabled()
        );
        assert_eq!(
            h.state_mut().begin_cancel_queue(&key),
            Err(BuildError::NotQueued)
        );
    }
    monitor.borrow_mut().updates = vec![queued_update(i64::MAX as u64)];
    h.state_mut().tick(&egui::Context::default(), 250);
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.run();
    assert!(
        h.query_by_label("Cancel queue item #9223372036854775807?")
            .is_some()
    );
    h.get_by_label("Keep queued").click();
    h.run();
    assert!(started.try_recv().is_err());
}
#[test]
fn queue_cancellation_confirmation_captures_number_and_revalidates_changed_or_stale_reports() {
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    monitor.borrow_mut().updates = vec![queued_update(42)];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.run();
    h.get_by_label("Cancel queued build").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert!(h.query_by_label("Cancel queue item #42?").is_some());
    assert!(h.get_by_label("Run build").accesskit_node().is_disabled());
    assert!(started.try_recv().is_err());
    monitor.borrow_mut().updates = vec![queued_update(43)];
    h.state_mut().tick(&egui::Context::default(), 125);
    h.run();
    assert!(
        h.get_by_label("Confirm cancellation")
            .accesskit_node()
            .is_disabled()
    );
    assert!(h.query_by_label("Cancel queue item #42?").is_some());
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(rusty_jenkins_tray::desktop::builds::BuildError::NotQueued)
    );
    assert!(started.try_recv().is_err());
    h.run();
    h.get_by_label("Cancel queued build").click_accesskit();
    h.run();
    assert!(h.query_by_label("Cancel queue item #43?").is_some());
    h.get_by_label("Keep queued").click();
    h.run();
    assert!(started.try_recv().is_err());
    h.get_by_label("Cancel queued build").click_accesskit();
    h.run();
    h.get_by_label("Confirm cancellation").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    assert_eq!(
        h.state().builds.as_ref().unwrap().pending_operation(),
        Some(rusty_jenkins_tray::desktop::builds::BuildOperation::CancelQueue(43))
    );
    assert!(
        h.query_by_label("Requesting cancellation for queue item #43…")
            .is_some()
    );
    assert!(h.get_by_label("Run build").accesskit_node().is_disabled());
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 250);
        std::thread::yield_now();
    }
    h.run();
    assert!(
        h.query_by_label(
            "Cancellation request accepted for queue item #43. Check Jenkins for completion."
        )
        .is_some()
    );
    assert!(h.query_by_label("Build queued.").is_none());
    assert_eq!(monitor.borrow().refreshes, 1);
    assert_eq!(
        h.state()
            .report
            .as_ref()
            .unwrap()
            .jobs
            .values()
            .next()
            .unwrap()
            .snapshot
            .as_ref()
            .unwrap()
            .last_build
            .as_ref()
            .unwrap()
            .building,
        Some(true)
    );
}

#[test]
fn queue_cancellation_admission_and_dismissal_never_dispatch_unobserved_stale_or_hidden_work() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let key = update(0).report.jobs.pop_first().unwrap().0;
    let (mut desktop, _, _) = setup(config());
    assert_eq!(desktop.begin_cancel_queue(&key), Err(BuildError::Stopped));
    assert_eq!(desktop.confirm_cancel_queue(), Err(BuildError::NotQueued));
    let (mut h, monitor, started, _release) = build_harness(Ok(()));
    assert_eq!(
        h.state_mut().begin_cancel_queue(&key),
        Err(BuildError::NotQueued)
    );
    h.run();
    assert!(
        h.get_by_label("Cancel queued build")
            .accesskit_node()
            .is_disabled()
    );
    for mode in 0..3 {
        let mut report = queued_update(42);
        match mode {
            0 => report.report.cancelled = true,
            1 => {
                report.report.jobs.values_mut().next().unwrap().error =
                    Some(rusty_jenkins_tray::polling::PollError::Read(
                        rusty_jenkins_tray::jenkins::ReadError::Transport,
                    ))
            }
            _ => {
                report
                    .report
                    .jobs
                    .values_mut()
                    .next()
                    .unwrap()
                    .snapshot
                    .as_mut()
                    .unwrap()
                    .queue_item = None
            }
        }
        monitor.borrow_mut().updates = vec![report];
        h.state_mut().tick(&egui::Context::default(), 125);
        h.run();
        assert!(
            h.get_by_label("Cancel queued build")
                .accesskit_node()
                .is_disabled()
        );
        assert_eq!(
            h.state_mut().begin_cancel_queue(&key),
            Err(BuildError::NotQueued)
        );
    }
    monitor.borrow_mut().updates = vec![queued_update(42)];
    h.state_mut().tick(&egui::Context::default(), 250);
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.run();
    h.get_by_label("Close window").click();
    h.run();
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::NotQueued)
    );
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.state_mut()
        .action(Action::Hide, &egui::Context::default());
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::NotQueued)
    );
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.state_mut().settings_open = true;
    h.run();
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::NotQueued)
    );
    h.state_mut().settings_open = false;
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.state_mut()
        .configuration
        .clear_selected(&key.controller)
        .unwrap();
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::NotQueued)
    );
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    assert_eq!(
        h.state_mut().begin_cancel_queue(&key),
        Err(BuildError::Stopped)
    );
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::Stopped)
    );
    assert!(started.try_recv().is_err());
}

#[test]
fn dispatched_queue_cancellation_survives_report_changes_and_quit_without_queued_build_feedback() {
    use rusty_jenkins_tray::{
        desktop::builds::{BuildError, BuildOperation},
        jenkins::TriggerError,
    };
    for (result, quitting) in [
        (Ok(()), false),
        (Ok(()), true),
        (Err(BuildError::Trigger(TriggerError::Uncertain)), false),
        (Err(BuildError::Trigger(TriggerError::Http(404))), false),
    ] {
        let (mut h, monitor, started, release) = build_harness(result);
        let key = update(0).report.jobs.pop_first().unwrap().0;
        monitor.borrow_mut().updates = vec![queued_update(42)];
        h.state_mut().tick(&egui::Context::default(), 0);
        h.state_mut().begin_cancel_queue(&key).unwrap();
        h.state_mut().confirm_cancel_queue().unwrap();
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(
            h.state_mut().begin_cancel_queue(&key),
            Err(BuildError::Busy)
        );
        monitor.borrow_mut().updates = vec![queued_update(43)];
        h.state_mut().tick(&egui::Context::default(), 125);
        h.run();
        assert!(
            h.query_by_label("Requesting cancellation for queue item #42…")
                .is_some()
        );
        if quitting {
            monitor.borrow_mut().finished = true;
            h.state_mut()
                .action(Action::Quit, &egui::Context::default());
            h.state_mut().tick(&egui::Context::default(), 250);
            assert!(!h.state().closed);
        }
        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while h.state().builds.as_ref().unwrap().pending_key().is_some() {
            assert!(std::time::Instant::now() < deadline);
            h.state_mut().tick(&egui::Context::default(), 375);
            std::thread::yield_now();
        }
        h.run();
        assert_eq!(
            h.state().builds.as_ref().unwrap().last_operation,
            Some(BuildOperation::CancelQueue(42))
        );
        assert!(h.query_by_label("Build queued.").is_none());
        if quitting {
            assert!(h.state().closed);
            assert_eq!(monitor.borrow().refreshes, 0);
        } else if result.is_ok() {
            assert!(
                h.query_by_label(
                    "Cancellation request accepted for queue item #42. Check Jenkins for completion."
                )
                .is_some()
            );
            assert_eq!(monitor.borrow().refreshes, 1);
        } else if result == Err(BuildError::Trigger(TriggerError::Http(404))) {
            assert!(h.query_by_label("Queue item #42 is no longer available or readable. Check Jenkins before trying again.").is_some());
            assert_eq!(monitor.borrow().refreshes, 0);
        } else {
            assert!(
                h.query_by_label_contains("Cancellation request for queue item #42:")
                    .is_some()
            );
            assert_eq!(monitor.borrow().refreshes, 0);
        }
    }
}

#[test]
fn queue_cancellation_confirmation_cancels_on_durable_removal_and_disables_while_another_action_runs()
 {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    monitor.borrow_mut().updates = vec![queued_update(42)];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.state_mut().begin_cancel_queue(&key).unwrap();
    // Inject independently accepted work to test confirmation revalidation.
    let configuration = h.state().configuration.clone();
    h.state_mut()
        .builds
        .as_mut()
        .unwrap()
        .request(key.clone(), &configuration)
        .unwrap();
    started.recv_timeout(Duration::from_secs(2)).unwrap();
    h.run();
    assert!(
        h.get_by_label("Confirm cancellation")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        h.query_by_label("Build actions are unavailable or busy.")
            .is_some()
    );
    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 125);
        std::thread::yield_now();
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    h.state_mut()
        .stop_monitoring(&key, &egui::Context::default())
        .unwrap();
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::NotQueued)
    );
    h.run();
    assert!(h.query_by_label("Confirm cancellation").is_none());
}

#[test]
fn queue_cancellation_requires_a_report_and_keeps_long_confirmation_dismissal_reachable() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, _, started, _) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    h.state_mut().report = None;
    assert_eq!(
        h.state_mut().begin_cancel_queue(&key),
        Err(BuildError::NotQueued)
    );
    h.state_mut().report = Some(queued_update(42).report);
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.state_mut().builds = None;
    h.run();
    assert!(
        h.get_by_label("Confirm cancellation")
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::Stopped)
    );
    assert!(started.try_recv().is_err());
    let (mut h, _, started, _) = build_harness(Ok(()));
    let mut c = Configuration::default();
    let controller = c.add_server("https://ci.example/", "CI").unwrap();
    let relative = format!("job/{}/", "long-identity-".repeat(150));
    c.set_selected(
        &controller,
        &[DiscoveredJob {
            path: vec!["Long job".into()],
            job: JobEntry {
                name: "Long job".into(),
                url: format!("{controller}{relative}"),
                class: None,
                color: None,
            },
        }],
        true,
    )
    .unwrap();
    let key = JobKey {
        controller,
        relative_url: relative,
    };
    let mut report = queued_update(42).report;
    let (_, view) = report.jobs.pop_first().unwrap();
    report.jobs.insert(key.clone(), view);
    h.state_mut().configuration = c;
    h.state_mut().report = Some(report);
    h.state_mut().begin_cancel_queue(&key).unwrap();
    h.set_size(egui::vec2(640., 420.));
    h.run();
    h.get_by_label("Keep queued").scroll_to_me();
    h.run();
    h.get_by_label("Keep queued").click();
    h.run();
    assert_eq!(
        h.state_mut().confirm_cancel_queue(),
        Err(BuildError::NotQueued)
    );
    assert!(started.try_recv().is_err());
}

#[test]
fn same_frame_navigation_hide_or_quit_takes_precedence_over_queue_cancellation_confirmation() {
    for action in ["Settings", "About", "Hide to tray", "Quit"] {
        let (mut h, monitor, _started, release) = build_harness(Ok(()));
        let key = update(0).report.jobs.pop_first().unwrap().0;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
        store
            .update(|c| {
                *c = config();
                Ok(())
            })
            .unwrap();
        h.state_mut().settings =
            Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
        monitor.borrow_mut().updates = vec![queued_update(42)];
        h.state_mut().tick(&egui::Context::default(), 0);
        h.state_mut().begin_cancel_queue(&key).unwrap();
        h.run();
        h.get_by_label(action).click_accesskit();
        h.get_by_label("Confirm cancellation").click_accesskit();
        h.run();
        match action {
            "Settings" => assert!(h.state().settings_open),
            "About" => assert!(h.query_by_label("Copy support report").is_some()),
            "Hide to tray" => assert!(!h.state().visible),
            _ => assert!(!h.state().builds.as_ref().unwrap().can_submit()),
        }
        assert!(h.query_by_label("Confirm cancellation").is_none());
        let dispatched = h.state().builds.as_ref().unwrap().pending_key().is_some();
        let _ = release.send(());
        assert!(
            !dispatched,
            "{action} must discard undispatched confirmation before a same-frame confirm can submit"
        );
    }
}

#[test]
fn failed_monitoring_cannot_confirm_queue_cancellation_from_an_old_cached_snapshot() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, monitor, _started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    monitor.borrow_mut().updates = vec![queued_update(42)];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.state_mut().begin_cancel_queue(&key).unwrap();
    monitor.borrow_mut().fail = true;
    h.state_mut().tick(&egui::Context::default(), 125);
    h.run();
    let disabled = h
        .get_by_label("Cancel queued build")
        .accesskit_node()
        .is_disabled();
    let confirmed = h.state_mut().confirm_cancel_queue();
    let _ = release.send(());
    assert!(
        disabled,
        "failed monitoring must not enable queue_cancellation from a cached snapshot"
    );
    assert_eq!(confirmed, Err(BuildError::NotQueued));
}

#[test]
fn dismissing_a_confirmation_wins_over_a_same_frame_confirm_event() {
    for queue in [false, true] {
        for close in [false, true] {
            let (mut h, monitor, _started, release) = build_harness(Ok(()));
            let key = update(0).report.jobs.pop_first().unwrap().0;
            monitor.borrow_mut().updates = vec![queued_update(42)];
            h.state_mut().tick(&egui::Context::default(), 0);
            if queue {
                h.state_mut().begin_cancel_queue(&key).unwrap();
            } else {
                h.state_mut().begin_abort(&key).unwrap();
            }
            h.run();
            let dismiss = if close {
                "Close window"
            } else if queue {
                "Keep queued"
            } else {
                "Cancel abort"
            };
            let confirm = if queue {
                "Confirm cancellation"
            } else {
                "Confirm abort"
            };
            h.get_by_label(dismiss).click_accesskit();
            h.get_by_label(confirm).click_accesskit();
            h.run();
            let dispatched = h.state().builds.as_ref().unwrap().pending_key().is_some();
            let _ = release.send(());
            assert!(
                !dispatched,
                "{dismiss} must take precedence over same-frame {confirm}"
            );
            assert!(h.query_by_label(confirm).is_none());
        }
    }
}

#[test]
fn rejected_abort_does_not_discard_an_eligible_queue_confirmation() {
    use rusty_jenkins_tray::desktop::builds::BuildError;
    let (mut h, monitor, started, _) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    let mut observation = queued_update(42);
    observation
        .report
        .jobs
        .get_mut(&key)
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .building = Some(false);
    monitor.borrow_mut().updates = vec![observation];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.state_mut().begin_cancel_queue(&key).unwrap();
    assert_eq!(h.state_mut().begin_abort(&key), Err(BuildError::NotRunning));
    h.run();
    assert!(
        h.query_by_label("Cancel queue item #42?").is_some(),
        "a rejected action must preserve the existing valid prompt"
    );
    assert!(started.try_recv().is_err());
    h.get_by_label("Keep queued").click();
    h.run();
}

#[test]
fn login_change_survives_hide_and_quit_without_refreshing_jenkins() {
    use rusty_jenkins_tray::desktop::login_controls::Panel;
    use rusty_jenkins_tray::login::{self, Backend, Command, Platform, Service, Store, Target};
    use std::sync::{Arc, Mutex, mpsc};
    struct Delayed {
        entered: mpsc::Sender<()>,
        wait: Mutex<mpsc::Receiver<()>>,
        value: Mutex<Option<String>>,
        fail: bool,
    }
    impl Store for Delayed {
        fn read(&self) -> Result<Option<String>, login::Error> {
            Ok(self.value.lock().unwrap().clone())
        }
        fn write(&self, value: Option<&str>) -> Result<(), login::Error> {
            self.entered.send(()).unwrap();
            self.wait
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(3))
                .unwrap();
            if self.fail {
                return Err(login::Error::Storage);
            }
            *self.value.lock().unwrap() = value.map(str::to_owned);
            Ok(())
        }
    }
    for fail in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let (entered, started) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let target = Target::new(
            Platform::Mac,
            "/Applications/Tray.app/Contents/MacOS/rusty-jenkins-tray",
            "/settings.json",
        )
        .unwrap();
        let mut service = Service::new(Backend::new(
            target,
            Arc::new(Delayed {
                entered,
                wait: Mutex::new(wait),
                value: Mutex::new(None),
                fail,
            }),
            directory.path().join("gate"),
        ));
        service.request(Command::Check).unwrap();
        let until = std::time::Instant::now() + Duration::from_secs(3);
        while service.busy() {
            assert!(std::time::Instant::now() < until);
            service.poll();
            std::thread::yield_now();
        }
        let (mut desktop, monitor, _) = setup(config());
        desktop.login = Some(Panel::new(Ok(service)));
        desktop
            .login
            .as_mut()
            .unwrap()
            .service
            .as_mut()
            .unwrap()
            .request(Command::Enable)
            .unwrap();
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        let ctx = egui::Context::default();
        desktop.action(Action::Hide, &ctx);
        desktop.tick(&ctx, 0);
        assert!(!desktop.visible);
        desktop.action(Action::Open, &ctx);
        let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
        h.run();
        monitor.borrow_mut().finished = true;
        h.state_mut().action(Action::Quit, &ctx);
        h.state_mut().tick(&ctx, 125);
        assert!(!h.state().closed);
        assert_eq!(
            h.state_mut()
                .login
                .as_mut()
                .unwrap()
                .service
                .as_mut()
                .unwrap()
                .request(Command::Check),
            Err(login::Error::Stopped)
        );
        release.send(()).unwrap();
        while !h.state().closed {
            assert!(std::time::Instant::now() < until);
            h.state_mut().tick(&ctx, 250);
            std::thread::yield_now();
        }
        h.run();
        assert_eq!(monitor.borrow().refreshes, 0);
        assert_eq!(monitor.borrow().joins, 1);
        assert_eq!(
            h.state().login.as_ref().unwrap().error(),
            if fail {
                Some(login::Error::Storage)
            } else {
                None
            }
        );
        if fail {
            assert!(
                h.query_by_label(&login::Error::Storage.to_string())
                    .is_some()
            );
        }
    }
}

#[test]
fn settings_login_panel_discards_undispatched_replacement_on_category_change_exit_or_hide() {
    use rusty_jenkins_tray::desktop::{login_controls::Panel, settings::ControllerSettings};
    use rusty_jenkins_tray::login::{Backend, Command, FileStore, Platform, Service, Target};
    let directory = tempfile::tempdir().unwrap();
    let entry = directory.path().join("entry");
    let old = Target::new(
        Platform::Mac,
        "/Applications/Old.app/Contents/MacOS/rusty-jenkins-tray",
        "/old.json",
    )
    .unwrap();
    std::fs::write(&entry, old.payload()).unwrap();
    let target = Target::new(
        Platform::Mac,
        "/Applications/New.app/Contents/MacOS/rusty-jenkins-tray",
        "/new.json",
    )
    .unwrap();
    let mut service = Service::new(Backend::new(
        target,
        std::sync::Arc::new(FileStore::new(entry.clone())),
        directory.path().join("gate"),
    ));
    service.request(Command::Check).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while service.busy() {
        assert!(std::time::Instant::now() < deadline);
        service.poll();
        std::thread::yield_now();
    }
    let (mut desktop, monitor, _) = setup(config());
    desktop.login = Some(Panel::new(Ok(service)));
    desktop.settings =
        Some(ControllerSettings::open(&directory.path().join("settings.json")).unwrap());
    desktop.settings_open = true;
    let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    h.get_by_label("General").click_accesskit();
    h.run();
    h.get_by_label("Replace login launch").click_accesskit();
    h.run();
    assert!(h.query_by_label("Confirm login replacement").is_some());
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    h.get_by_label("General").click_accesskit();
    h.run();
    assert!(h.query_by_label("Confirm login replacement").is_none());
    for hide in [true, false] {
        h.state_mut().settings_open = true;
        h.get_by_label("Replace login launch").scroll_to_me();
        h.run();
        h.get_by_label("Replace login launch").click_accesskit();
        h.run();
        assert!(h.query_by_label("Confirm login replacement").is_some());
        if hide {
            h.state_mut()
                .action(Action::Hide, &egui::Context::default());
            h.run();
            assert!(h.query_by_label("Confirm login replacement").is_none());
            h.state_mut()
                .action(Action::Open, &egui::Context::default());
        } else {
            h.get_by_label("Back to monitor").click_accesskit();
            h.run();
            assert!(!h.state().settings_open);
        }
        assert_eq!(std::fs::read_to_string(&entry).unwrap(), old.payload());
    }
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn unavailable_login_service_does_not_block_quit() {
    let (mut desktop, monitor, _) = setup(config());
    desktop.login = Some(rusty_jenkins_tray::desktop::login_controls::Panel::new(
        Err(rusty_jenkins_tray::login::Error::Unavailable),
    ));
    monitor.borrow_mut().finished = true;
    let ctx = egui::Context::default();
    desktop.action(Action::Quit, &ctx);
    desktop.tick(&ctx, 0);
    assert!(desktop.closed);
}

#[test]
fn support_history_filters_revisions_and_never_includes_private_job_data() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    desktop.action(Action::Refresh, &ctx);
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&ctx, 0);
    assert!(!desktop.support_report().contains("report:"));
    let mut report = update(1);
    report.report.cancelled = true;
    report.report.jobs.values_mut().next().unwrap().error =
        Some(rusty_jenkins_tray::polling::PollError::Cancelled);
    monitor.borrow_mut().updates = vec![report];
    tray.borrow_mut().fail = true;
    desktop.tick(&ctx, 125);
    desktop.action(Action::Cancel, &ctx);
    monitor.borrow_mut().fail = true;
    tray.borrow_mut().fail = true;
    desktop.tick(&ctx, 250);
    desktop.action(Action::Refresh, &ctx);
    desktop.tick(&ctx, 375);
    desktop.action(Action::Quit, &ctx);
    desktop.action(Action::Quit, &ctx);
    let support = desktop.support_report();
    assert!(support.contains("Servers: 1\nSelected jobs: 1"));
    assert!(support.contains("report: jobs=1 errors=1 cancelled=true"));
    for fixed in [
        "session started",
        "refresh requested",
        "cancel requested",
        "worker failed",
        "tray failed",
        "quit requested",
    ] {
        assert_eq!(support.matches(fixed).count(), 1, "{fixed}: {support}");
    }
    for secret in [
        "https://",
        "ci.example",
        "job/api",
        "Production CI",
        "Platform / API",
        "API",
    ] {
        assert!(!support.contains(secret));
    }
}

fn about_harness(desktop: Desktop) -> Harness<'static, (Desktop, Vec<String>)> {
    Harness::builder()
        .with_size(egui::vec2(640.0, 420.0))
        .build_ui_state(
            |ui, state: &mut (Desktop, Vec<String>)| {
                state.0.show(ui);
                ui.ctx().output_mut(|output| {
                    for command in &output.commands {
                        if let egui::OutputCommand::CopyText(text) = command {
                            state.1.push(text.clone());
                        }
                    }
                });
            },
            (desktop, Vec::new()),
        )
}

#[test]
fn about_metadata_explicit_copy_and_monitoring_continue_at_minimum_window_size() {
    let (desktop, monitor, _) = setup(config());
    let mut h = about_harness(desktop);
    h.get_by_label("About").click_accesskit();
    h.run();
    assert!(h.query_by_label("Rusty Jenkins Tray").is_some());
    assert!(
        h.query_by_label(&format!("Version: {}", env!("CARGO_PKG_VERSION")))
            .is_some()
    );
    assert!(h.query_by_label("License: MIT").is_some());
    assert!(
        h.query_by_label(&format!(
            "Platform: {} / {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ))
        .is_some()
    );
    assert!(h.state().1.is_empty());
    monitor.borrow_mut().updates = vec![update(0)];
    h.state_mut().0.tick(&egui::Context::default(), 0);
    h.run();
    h.get_by_label("Copy support report").click_accesskit();
    h.run();
    assert_eq!(h.state().1, vec![h.state().0.support_report()]);
    assert!(h.query_by_label("Copy requested.").is_some());
    h.get_by_label("Back").click_accesskit();
    h.run();
    assert!(h.query_by_label("Search jobs").is_some());
    assert!(h.state().0.report.is_some());
    assert_eq!(monitor.borrow().stops, 0);
    h.get_by_label("About").click_accesskit();
    h.run();
    assert!(h.query_by_label("Copy requested.").is_none());
    h.state_mut()
        .0
        .action(Action::Hide, &egui::Context::default());
    h.state_mut()
        .0
        .action(Action::Open, &egui::Context::default());
    h.run();
    assert!(h.query_by_label("Search jobs").is_some());
    h.get_by_label("About").click_accesskit();
    h.run();
    h.state_mut()
        .0
        .action(Action::Quit, &egui::Context::default());
    h.run();
    assert!(h.query_by_label("Copy support report").is_none());
}

#[test]
fn about_returns_to_settings_and_discards_sensitive_drafts() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, _, _) = setup(config());
    desktop.settings = Some(
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(
            &directory.path().join("settings.json"),
        )
        .unwrap(),
    );
    desktop.settings_open = true;
    desktop
        .settings
        .as_mut()
        .unwrap()
        .select("https://ci.example/");
    desktop.settings.as_mut().unwrap().request_remove();
    desktop
        .settings
        .as_mut()
        .unwrap()
        .authentication
        .token
        .push_str("private-token");
    let mut h = about_harness(desktop);
    h.get_by_label("About").click_accesskit();
    h.run();
    assert!(
        h.state()
            .0
            .settings
            .as_ref()
            .unwrap()
            .authentication
            .token
            .is_empty()
    );
    h.get_by_label("Back").click_accesskit();
    h.run();
    assert!(h.state().0.settings_open);
    assert_eq!(
        h.state_mut().0.settings.as_mut().unwrap().confirm_remove(),
        Ok(false)
    );
    assert!(h.query_by_label("Back to monitor").is_some());
}

#[test]
fn about_navigation_discards_same_frame_new_build_requests_and_confirmations() {
    for label in ["Run build", "Abort build", "Cancel queued build"] {
        let (mut h, monitor, _started, release) = build_harness(Ok(()));
        monitor.borrow_mut().updates = vec![queued_update(42)];
        h.state_mut().tick(&egui::Context::default(), 0);
        h.run();
        let events: Vec<_> = ["About", label]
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
        let pending = h.state().builds.as_ref().unwrap().pending_key().is_some();
        let _ = release.send(());
        assert!(!pending, "About must discard same-frame {label}");
        h.get_by_label("Back").click_accesskit();
        h.run();
        assert!(h.query_by_label("Confirm abort").is_none(), "{label}");
        assert!(
            h.query_by_label("Confirm cancellation").is_none(),
            "{label}"
        );
    }
}

#[test]
fn about_navigation_discards_same_frame_settings_save() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let (mut desktop, _, _) = setup(Configuration::default());
    let mut settings =
        rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap();
    settings.name = "New server".into();
    settings.url = "https://new.example/".into();
    desktop.settings = Some(settings);
    desktop.settings_open = true;
    let mut h = about_harness(desktop);
    let events: Vec<_> = ["About", "Save server"]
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
    assert!(h.state().0.configuration.servers().is_empty());
    assert!(!path.exists());
}

#[test]
fn about_keeps_already_accepted_builds_running_and_refreshes_after_completion() {
    let (mut h, _monitor, _started, release) = build_harness(Ok(()));
    h.get_by_label("Run build").click_accesskit();
    h.run();
    h.get_by_label("About").click_accesskit();
    h.run();
    let pending = h.state().builds.as_ref().unwrap().pending_key().is_some();
    release.send(()).unwrap();
    assert!(pending);
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 125);
        std::thread::yield_now();
    }
    h.run();
    assert!(h.query_by_label("Copy support report").is_some());
    assert!(h.state().support_report().contains("refresh requested"));
}

#[test]
fn project_acknowledgement_is_durable_and_save_failure_keeps_policy() {
    use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let config = config();
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config.clone();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(config);
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    monitor.borrow_mut().updates = vec![update(0)];
    desktop.tick(&egui::Context::default(), 0);
    let key = desktop
        .report
        .as_ref()
        .unwrap()
        .jobs
        .keys()
        .next()
        .unwrap()
        .clone();
    desktop.acknowledge_project(&key, true).unwrap();
    assert_eq!(desktop.status().result, BuildResult::Successful);
    assert_eq!(monitor.borrow().refreshes, 0);
    let loaded = ConfigStore::open(&path).unwrap().config().clone();
    assert!(loaded.is_project_acknowledged(&key));
    let (mut restarted, next, _) = setup(loaded);
    restarted.settings = Some(ControllerSettings::open(&path).unwrap());
    next.borrow_mut().updates = vec![update(0)];
    restarted.tick(&egui::Context::default(), 0);
    assert_eq!(restarted.status().result, BuildResult::Successful);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(restarted.acknowledge_project(&key, false).is_err());
    assert_eq!(restarted.status().result, BuildResult::Successful);
    assert!(restarted.configuration.is_project_acknowledged(&key));
    assert_eq!(next.borrow().refreshes, 0);
    std::fs::remove_dir(&path).unwrap();
    restarted.acknowledge_project(&key, false).unwrap();
    assert_eq!(restarted.status().result, BuildResult::Failed);
    assert!(
        !ConfigStore::open(&path)
            .unwrap()
            .config()
            .is_project_acknowledged(&key)
    );
}

#[test]
fn saved_acknowledgement_can_be_cleared_while_stale_and_errors_are_visible() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut desktop, monitor, _) = removal_desktop(&path);
    let key = desktop
        .report
        .as_ref()
        .unwrap()
        .jobs
        .keys()
        .next()
        .unwrap()
        .clone();
    desktop.acknowledge_project(&key, true).unwrap();
    let mut stale = update(0);
    stale.report.jobs.get_mut(&key).unwrap().error =
        Some(rusty_jenkins_tray::polling::PollError::Read(
            rusty_jenkins_tray::jenkins::ReadError::Transport,
        ));
    monitor.borrow_mut().updates = vec![stale];
    desktop.tick(&egui::Context::default(), 1);
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(h.query_by_label("Project acknowledgement saved").is_some());
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    h.get_by_label("Clear acknowledgement").click();
    h.run();
    assert!(
        h.query_by_label_contains("Unable to save acknowledgement.")
            .is_some()
    );
    assert!(h.state().configuration.is_project_acknowledged(&key));
    std::fs::remove_dir(&path).unwrap();
    h.get_by_label("Clear acknowledgement").click();
    h.run();
    assert!(!h.state().configuration.is_project_acknowledged(&key));
    assert!(h.query_by_label("Project acknowledgement saved").is_none());
    assert!(
        h.query_by_label_contains("Unable to save acknowledgement.")
            .is_none()
    );
    assert_eq!(monitor.borrow().refreshes, 0);
    h.state_mut()
        .action(Action::Quit, &egui::Context::default());
    assert!(!h.state_mut().acknowledge_project(&key, true).unwrap());
    let (mut controlled, _, _) = setup(config());
    assert!(!controlled.acknowledge_project(&key, true).unwrap());
}

#[test]
fn temporary_build_acknowledgement_can_clear_without_saving_and_failed_project_save_preserves_it() {
    for alerts_available in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let (desktop, monitor, _) = removal_desktop(&path);
        let key = desktop
            .report
            .as_ref()
            .unwrap()
            .jobs
            .keys()
            .next()
            .unwrap()
            .clone();
        let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        if alerts_available {
            h.state_mut().alerts = Some(rusty_jenkins_tray::alerts::AlertService::spawn(Box::new(
                FakeAlerts(std::sync::Arc::new(std::sync::Mutex::new(
                    AlertState::default(),
                ))),
            )));
        }
        h.get_by_label("Acknowledge build").click();
        h.run();
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(h.state_mut().acknowledge_project(&key, true).is_err());
        assert_eq!(h.state().status().result, BuildResult::Successful);
        h.run();
        h.get_by_label("Clear acknowledgement").click();
        h.run();
        assert_eq!(h.state().status().result, BuildResult::Failed);
        assert_eq!(monitor.borrow().refreshes, 0);
        assert!(path.is_dir());
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, bytes).unwrap();
    }
}

#[test]
fn project_save_invalidates_queued_alerts_only_on_success() {
    use rusty_jenkins_tray::alerts::{
        AlertBackend, AlertError, AlertMessage, AlertService, Permission,
    };
    use std::sync::mpsc;
    struct Gate {
        first: bool,
        started: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
        sent: mpsc::Sender<()>,
    }
    impl AlertBackend for Gate {
        fn permission(&mut self, request: bool) -> Result<Permission, AlertError> {
            if self.first || request {
                self.first = false;
                self.started.send(()).unwrap();
                self.release.recv().unwrap();
            }
            Ok(Permission::Granted)
        }
        fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
            self.sent.send(()).unwrap();
            Ok(())
        }
    }
    for fail in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let (mut desktop, monitor, _) = removal_desktop(&path);
        let key = desktop
            .report
            .as_ref()
            .unwrap()
            .jobs
            .keys()
            .next()
            .unwrap()
            .clone();
        let (started, start) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let (sent, messages) = mpsc::channel();
        let mut alerts = AlertService::spawn(Box::new(Gate {
            first: true,
            started,
            release: wait,
            sent,
        }));
        alerts.check().unwrap();
        start.recv_timeout(Duration::from_secs(2)).unwrap();
        alerts.submit(AlertMessage::test(false)).unwrap();
        desktop.alerts = Some(alerts);
        if fail {
            std::fs::remove_file(&path).unwrap();
            std::fs::create_dir(&path).unwrap();
        }
        assert_eq!(desktop.acknowledge_project(&key, true).is_err(), fail);
        release.send(()).unwrap();
        // A second management request is a FIFO barrier after the queued delivery.
        let alerts = desktop.alerts.as_mut().unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while alerts.management_pending() {
            assert!(std::time::Instant::now() < deadline);
            alerts.poll();
            std::thread::yield_now();
        }
        alerts.allow().unwrap();
        start.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(messages.try_recv().is_ok(), fail);
        release.send(()).unwrap();
        alerts.stop();
        alerts.join().unwrap();
        assert_eq!(monitor.borrow().refreshes, 0);
    }
}

#[test]
fn wav_preview_is_explicit_session_only_and_permission_independent() {
    use rusty_jenkins_tray::alerts::AlertService;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (mut desktop, monitor, _) = setup(Configuration::default());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    desktop.settings_open = true;
    let state = std::sync::Arc::new(std::sync::Mutex::new(AlertState::default()));
    desktop.alerts = Some(AlertService::spawn(Box::new(FakeAlerts(state.clone()))));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000., 1700.))
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    h.get_by_label("WAV file path").focus();
    h.run();
    h.input_mut()
        .events
        .push(egui::Event::Text("private-relative-name.wav".into()));
    h.run();
    assert!(!h.state().alerts.as_ref().unwrap().management_pending());
    h.get_by_label("Preview WAV").click_accesskit();
    h.run();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while h.state().alerts.as_ref().unwrap().management_pending() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 0);
        std::thread::yield_now();
    }
    h.run();
    assert!(
        h.query_by_label("Choose an absolute path to a WAV file.")
            .is_some()
    );
    h.state_mut().alerts.as_mut().unwrap().preview_result = Some(Ok(()));
    h.run();
    assert!(h.query_by_label("WAV preview finished.").is_some());
    h.get_by_label("WAV file path").focus();
    h.run();
    h.input_mut().events.push(egui::Event::Text("2".into()));
    h.run();
    assert!(h.query_by_label("WAV preview finished.").is_none());
    let calls = state.lock().unwrap();
    assert!(calls.permissions.is_empty());
    assert!(calls.messages.is_empty());
    assert_eq!(monitor.borrow().refreshes, 0);
    assert!(!path.exists());
}

#[test]
fn custom_wav_settings_save_and_clear_with_banners_off() {
    use rusty_jenkins_tray::alerts::SoundKind;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    let (mut desktop, monitor, _) = setup(Configuration::default());
    desktop.settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&file).unwrap());
    desktop.settings_open = true;
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000., 1700.))
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    h.get_by_label("Play notification sound").click_accesskit();
    h.run();
    assert!(h.state().configuration.delivery().sound);
    assert!(!h.state().configuration.delivery().enabled);
    h.get_by_label("Custom build sounds").click_accesskit();
    h.run();
    h.get_by_label("Custom WAV file").focus();
    h.run();
    h.input_mut()
        .events
        .push(egui::Event::Text("/fixtures/failed.wav".into()));
    h.run();
    h.get_by_label("Save WAV").click_accesskit();
    h.run();
    assert_eq!(
        h.state().configuration.custom_sounds()[&SoundKind::Failed],
        "/fixtures/failed.wav"
    );
    h.get_by_label("Clear WAV").click_accesskit();
    h.run();
    assert!(h.state().configuration.custom_sounds().is_empty());
    h.get_by_role(egui::accesskit::Role::ComboBox).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    for kind in SoundKind::PRIORITY {
        assert!(h.query_by_label(kind.label()).is_some(), "{kind:?}");
    }
    h.get_by_label("Fixed").click_accesskit();
    h.run();
    h.get_by_label("Custom WAV file").focus();
    h.run();
    h.input_mut()
        .events
        .push(egui::Event::Text("relative.wav".into()));
    h.run();
    h.get_by_label("Save WAV").click_accesskit();
    h.run();
    assert!(
        h.query_by_label("Enter an absolute path to a WAV file.")
            .is_some()
    );
    assert!(h.state().configuration.custom_sounds().is_empty());

    h.state_mut().alerts = Some(rusty_jenkins_tray::alerts::AlertService::spawn(Box::new(
        FakeAlerts(Default::default()),
    )));
    h.state_mut().alerts.as_mut().unwrap().sound_error =
        Some(rusty_jenkins_tray::alerts::SoundError::Playback);
    h.run();
    assert!(
        h.query_by_label_contains("Custom build sound: Unable to play")
            .is_some()
    );
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn custom_wav_delivery_runs_once_without_banners_and_silences_matching_banners() {
    use rusty_jenkins_tray::alerts::{AlertService, DeliverySettings, SoundKind};
    for enabled in [false, true] {
        let mut configuration = config();
        configuration.set_delivery(DeliverySettings {
            enabled,
            sound: true,
        });
        configuration
            .set_custom_sound(SoundKind::StillFailing, "/fixtures/failed.wav")
            .unwrap();
        let (mut desktop, monitor, _) = setup(configuration);
        let observed = std::sync::Arc::new(std::sync::Mutex::new(AlertState::default()));
        desktop.alerts = Some(AlertService::spawn(Box::new(FakeAlerts(observed.clone()))));
        let ctx = egui::Context::default();
        monitor.borrow_mut().updates = vec![update(0)];
        desktop.tick(&ctx, 0);
        desktop.action(Action::Hide, &ctx);
        let mut after = update(0);
        let build = after
            .report
            .jobs
            .values_mut()
            .next()
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .last_build
            .as_mut()
            .unwrap();
        build.number += 1;
        build.result = Some("FAILURE".into());
        for _ in 0..2 {
            monitor.borrow_mut().updates.push(after.clone());
            desktop.tick(&ctx, 0);
        }
        // A check queued behind the deliveries gives the test a FIFO completion barrier.
        desktop.alerts.as_mut().unwrap().check().unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while desktop.alerts.as_ref().unwrap().management_pending() {
            desktop.tick(&ctx, 0);
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        let state = observed.lock().unwrap();
        assert_eq!(state.sounds, [PathBuf::from("/fixtures/failed.wav")]);
        assert_eq!(state.permissions, vec![false; usize::from(enabled) + 1]);
        assert_eq!(state.messages.len(), usize::from(enabled));
        assert!(state.messages.iter().all(|message| !message.sound));
    }
}

#[test]
fn tray_job_tooltip_updates_without_reinstalling_the_same_icon() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    let mut report = update(0);
    monitor.borrow_mut().updates.push(report.clone());
    desktop.tick(&ctx, 0);
    assert_eq!(
        tray.borrow().tooltips,
        ["Jenkins: Failed | Building\nFailed · Platform / API"]
    );
    assert_eq!(tray.borrow().frames.len(), 1);

    let view = report.report.jobs.values_mut().next().unwrap();
    view.path = vec!["Platform".into(), "Workers".into()];
    monitor.borrow_mut().updates.push(report.clone());
    desktop.tick(&ctx, 0);
    assert_eq!(tray.borrow().tooltips.len(), 2);
    assert!(tray.borrow().tooltips[1].ends_with("Platform / Workers"));
    assert_eq!(tray.borrow().frames.len(), 1);

    report.request_id = 99;
    report.report.jobs.clear();
    monitor.borrow_mut().updates.push(report);
    desktop.tick(&ctx, 125);
    assert_eq!(tray.borrow().frames.len(), 2);
    assert_eq!(tray.borrow().tooltips.len(), 2);
}

#[test]
fn tray_job_tooltip_prioritizes_and_bounds_unicode_names() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    let mut report = update(0);
    let (key, failed) = report.report.jobs.pop_first().unwrap();
    for (number, color) in ["yellow", "red", "red"].into_iter().enumerate() {
        let key = JobKey {
            relative_url: format!("job/{number}/"),
            ..key.clone()
        };
        let mut view = failed.clone();
        view.path = vec![format!("job-{number}-\0\n{}", "🧪".repeat(100))];
        view.snapshot.as_mut().unwrap().color = color.into();
        report.report.jobs.insert(key, view);
    }
    monitor.borrow_mut().updates.push(report);
    desktop.tick(&ctx, 0);
    let state = tray.borrow();
    let text = state.tooltips.last().unwrap();
    assert!(text.encode_utf16().count() <= 127);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "Jenkins: Failed");
    assert!(lines[1].starts_with("Failed · job-1-"));
    assert!(lines[2].starts_with("Failed · job-2-"));
    assert!(lines[1].ends_with('…') && lines[2].ends_with('…'));
    assert_eq!(lines[3], "+1 more");
    assert!(!text.contains('\0'));
}

#[test]
fn tray_job_tooltip_uses_effective_acknowledgements_and_omits_cancelled_details() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    let mut report = update(0);
    let key = report.report.jobs.first_key_value().unwrap().0.clone();
    let (other, mut building) = (
        JobKey {
            relative_url: "job/other/".into(),
            ..key.clone()
        },
        report.report.jobs[&key].clone(),
    );
    building.path = vec!["Other".into()];
    building.snapshot.as_mut().unwrap().color = "blue_anime".into();
    report.report.jobs.insert(other, building);
    monitor.borrow_mut().updates.push(report.clone());
    desktop.tick(&ctx, 0);
    assert!(
        tray.borrow()
            .tooltips
            .last()
            .unwrap()
            .contains("Platform / API")
    );
    assert!(desktop.acknowledge_project(&key, true).unwrap());
    desktop.tick(&ctx, 0);
    assert_eq!(
        tray.borrow().tooltips.last().unwrap(),
        "Jenkins: Successful | Building\nBuilding · Other"
    );

    report.report.cancelled = true;
    monitor.borrow_mut().updates.push(report);
    desktop.tick(&ctx, 0);
    assert_eq!(tray.borrow().tooltips.last().unwrap(), "Jenkins: Failed");
}

#[test]
fn tray_job_tooltip_keeps_the_first_tie_when_a_higher_rank_arrives() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    let mut report = update(0);
    let (key, template) = report.report.jobs.pop_first().unwrap();
    for (number, color) in ["yellow", "yellow", "red"].into_iter().enumerate() {
        let key = JobKey {
            relative_url: format!("job/{number}/"),
            ..key.clone()
        };
        let mut view = template.clone();
        view.path = vec![format!("job-{number}\u{2028}\u{202e}end")];
        view.snapshot.as_mut().unwrap().color = color.into();
        report.report.jobs.insert(key, view);
    }
    monitor.borrow_mut().updates.push(report);
    desktop.tick(&ctx, 0);
    assert_eq!(
        tray.borrow().tooltips.last().unwrap(),
        "Jenkins: Failed\nFailed · job-2  end\nUnstable · job-0  end\n+1 more"
    );
}

#[test]
fn a_tooltip_only_native_failure_reveals_the_window() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    let mut report = update(0);
    monitor.borrow_mut().updates.push(report.clone());
    desktop.tick(&ctx, 0);
    desktop.action(Action::Hide, &ctx);
    assert!(!desktop.visible);
    tray.borrow_mut().fail = true;
    report.report.jobs.values_mut().next().unwrap().path = vec!["Replacement".into()];
    monitor.borrow_mut().updates.push(report);
    desktop.tick(&ctx, 0);
    assert!(desktop.visible);
    assert_eq!(desktop.error, Some(DesktopError::Tray));
    assert_eq!(tray.borrow().frames.len(), 1);
}

#[test]
fn tray_job_tooltip_distinguishes_read_errors_and_stuck_jobs_until_the_worker_stops() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    let mut report = update(0);
    let (key, view) = report.report.jobs.first_key_value().unwrap();
    let (mut key, mut unreadable) = (key.clone(), view.clone());
    unreadable.path = vec!["Unreadable".into()];
    unreadable.snapshot = None;
    unreadable.error = Some(rusty_jenkins_tray::polling::PollError::Read(
        rusty_jenkins_tray::jenkins::ReadError::Transport,
    ));
    let stuck = report
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap();
    stuck.color = "blue".into();
    stuck.queue_item = Some(rusty_jenkins_tray::jenkins::QueueItem {
        id: Some(1),
        stuck: true,
        why: Some("Private queue details".into()),
        in_queue_since: None,
    });
    key.relative_url = "job/unreadable/".into();
    report.report.jobs.insert(key, unreadable);
    monitor.borrow_mut().updates.push(report);
    desktop.tick(&ctx, 0);
    assert_eq!(
        tray.borrow().tooltips.last().unwrap(),
        "Jenkins: Indeterminate | Stuck\nIndeterminate · Unreadable\nStuck · Platform / API"
    );
    monitor.borrow_mut().fail = true;
    desktop.tick(&ctx, 0);
    assert_eq!(
        tray.borrow().tooltips.last().unwrap(),
        "Jenkins: Indeterminate"
    );
}

#[path = "support/job_context_menu.rs"]
mod job_context_menu;
