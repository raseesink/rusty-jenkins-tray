use super::*;
use std::sync::mpsc;
fn settings() -> (tempfile::TempDir, ControllerSettings) {
    let root = tempfile::tempdir().unwrap();
    let s = ControllerSettings::open(&root.path().join("settings.json")).unwrap();
    (root, s)
}
fn finish(s: &mut ControllerSettings) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while s.import.busy() {
        assert!(std::time::Instant::now() < deadline);
        s.poll_import();
        std::thread::yield_now();
    }
}
fn blocked(s: &mut ControllerSettings, commit: bool) -> mpsc::Sender<()> {
    let (send, wait) = mpsc::channel();
    s.import.committing = commit;
    s.import.opened = true;
    s.import.task = Some(thread::spawn(move || {
        wait.recv().unwrap();
        Outcome::Read(
            Ok(crate::legacy_import::decode(br#"{"servers":[]}"#).unwrap()),
            Configuration::default(),
        )
    }));
    send
}
#[test]
fn one_read_is_owned_discarded_after_cancel_and_panics_do_not_publish() {
    let (root, mut s) = settings();
    assert!(!s.start_import());
    let release = blocked(&mut s, false);
    assert!(!s.inspect_import());
    assert!(!s.start_import());
    assert!(!s.import.is_finished());
    assert!(!s.poll_import());
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        s.show(ui);
    });
    output.textures_delta.clear();
    s.import.cancel();
    s.import.opened = true;
    release.send(()).unwrap();
    finish(&mut s);
    assert!(s.import.preview.is_none());
    assert!(!root.path().join("settings.json").exists());
    s.import.task = Some(thread::spawn(|| panic!("private source panic")));
    finish(&mut s);
    assert_eq!(s.import.error, Some(Error::Source));
    assert!(!s.import.committing());
}
#[test]
fn committing_unknown_outcomes_suspend_writes_until_restart() {
    let (_, mut s) = settings();
    let path = s.store.suspend();
    assert_eq!(
        s.set_project_acknowledged(
            &crate::polling::JobKey {
                controller: "https://ci.example/".into(),
                relative_url: "job/a/".into()
            },
            true
        ),
        Err(ConfigError::Busy)
    );
    assert_eq!(s.set_automatic_update_checks(false), Err(ConfigError::Busy));
    assert_eq!(s.set_dark_theme(true), Err(ConfigError::Busy));
    assert!(!s.configuration().dark_theme());
    s.name = "Suspended".into();
    s.url = "https://suspended.example/".into();
    assert_eq!(
        s.save(),
        Err(SettingsError::Configuration(ConfigError::Busy))
    );
    s.import.committing = true;
    s.import.opened = true;
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        s.show(ui);
    });
    output.textures_delta.clear();
    s.import.task = Some(thread::spawn(|| panic!("private commit panic")));
    finish(&mut s);
    assert_eq!(s.import.error, Some(Error::Worker));
    assert!(s.import.committing());
    s.import.cancel();
    assert!(s.import.opened);
    assert!(!s.inspect_import());
    assert!(!s.start_import());
    s.name = "draft".into();
    s.new_server();
    assert_eq!(s.name, "draft");
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        s.show(ui);
    });
    output.textures_delta.clear();
    assert!(!path.exists());
}
#[test]
fn failures_recover_current_settings_or_lock_if_no_recovery_is_possible() {
    let (root, mut s) = settings();
    let source = root.path().join("source");
    std::fs::write(&source, br#"{"servers":[]}"#).unwrap();
    s.import.path = source.to_string_lossy().into_owned();
    assert!(s.inspect_import());
    finish(&mut s);
    s.store
        .update(|c| {
            c.add_server("https://existing.example/", "Existing")?;
            Ok(())
        })
        .unwrap();
    assert!(s.start_import());
    finish(&mut s);
    assert_eq!(s.import.error, Some(Error::Changed));
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        s.show(ui);
    });
    output.textures_delta.clear();
    assert!(!s.import.committing());
    assert_eq!(s.configuration().servers().len(), 1);
    // Clear source notices/preview paths are reachable in ordinary empty previews.
    assert!(s.inspect_import());
    finish(&mut s);
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        s.show(ui);
    });
    output.textures_delta.clear();
    std::fs::remove_file(root.path().join("settings.json")).unwrap();
    std::fs::create_dir(root.path().join("settings.json")).unwrap();
    assert!(s.start_import());
    finish(&mut s);
    assert_eq!(s.import.error, Some(Error::Worker));
    assert!(s.import.committing());
}
#[test]
fn background_drop_finishes_accepted_work_and_duplicate_start_is_refused() {
    let (_, mut s) = settings();
    let release = blocked(&mut s, true);
    assert!(!s.start_import());
    assert!(!s.inspect_import());
    s.import.cancel();
    assert!(s.import.opened);
    let (done, wait) = mpsc::channel();
    let dropper = thread::spawn(move || {
        drop(s);
        done.send(()).unwrap();
    });
    assert!(wait.try_recv().is_err());
    release.send(()).unwrap();
    wait.recv_timeout(std::time::Duration::from_secs(2))
        .unwrap();
    dropper.join().unwrap();
}

struct FinishedMonitor;
impl crate::desktop::Monitoring for FinishedMonitor {
    fn updates(
        &mut self,
    ) -> Result<Vec<crate::polling::WorkerUpdate>, crate::polling::WorkerError> {
        Ok(Vec::new())
    }
    fn refresh(&mut self, _: &Configuration) -> Result<u64, crate::polling::WorkerError> {
        Ok(1)
    }
    fn cancel(&mut self) {}
    fn stop(&mut self) {}
    fn is_finished(&self) -> bool {
        true
    }
    fn join(&mut self) -> Result<(), crate::polling::WorkerError> {
        Ok(())
    }
}
struct NoTray;
impl crate::desktop::Tray for NoTray {
    fn actions(&mut self) -> Vec<crate::desktop::Action> {
        Vec::new()
    }
    fn update(
        &mut self,
        _: crate::BuildStatus,
        _: u64,
    ) -> Result<(), crate::desktop::DesktopError> {
        Ok(())
    }
}

#[test]
fn suspended_theme_widget_retains_the_committed_palette() {
    use egui_kittest::{Harness, kittest::Queryable};
    let (_root, mut s) = settings();
    s.store.suspend();
    let mut desktop = crate::desktop::Desktop::new(
        Configuration::default(),
        Box::new(FinishedMonitor),
        Box::new(NoTray),
    );
    desktop.settings = Some(s);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, d: &mut crate::desktop::Desktop| d.show(ui), desktop);
    h.get_by_label("Dark theme").click_accesskit();
    h.run();
    assert!(!h.state().dark);
    assert!(
        !h.state()
            .settings
            .as_ref()
            .unwrap()
            .configuration()
            .dark_theme()
    );
    assert!(h.query_by_label_contains("Unable to save theme").is_some());
}
#[test]
fn hidden_success_publishes_and_quit_waits_for_accepted_commit() {
    for quit in [false, true] {
        let (root, mut s) = settings();
        let path = s.store.suspend();
        let candidate =
            crate::legacy_import::decode(br#"{"servers":[{"url":"https://captured.example/"}]}"#)
                .unwrap();
        let (release, wait) = mpsc::channel();
        s.import.committing = true;
        s.import.opened = true;
        s.import.task = Some(thread::spawn(move || {
            wait.recv().unwrap();
            Outcome::Commit(
                migration::commit(
                    &path,
                    &Configuration::default(),
                    candidate,
                    Choices {
                        secrets: false,
                        preferences: false,
                    },
                    &mut None,
                ),
                None,
            )
        }));
        let mut desktop = crate::desktop::Desktop::new(
            Configuration::default(),
            Box::new(FinishedMonitor),
            Box::new(NoTray),
        );
        desktop.settings = Some(s);
        desktop.settings_open = true;
        let ctx = egui::Context::default();
        desktop.action(crate::desktop::Action::Hide, &ctx);
        desktop.tick(&ctx, 0);
        assert!(!desktop.closed);
        assert!(!desktop.visible);
        assert!(desktop.settings.as_ref().unwrap().import.busy());
        if !quit {
            for destination in [
                crate::desktop::Action::About,
                crate::desktop::Action::Settings,
            ] {
                desktop.action(destination, &ctx);
                assert!(desktop.visible && desktop.settings_open);
                assert!(desktop.settings.as_ref().unwrap().import.busy());
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| desktop.show(ui));
                output.textures_delta.clear();
                assert!(desktop.settings.as_ref().unwrap().import.committing());
            }
        }
        if quit {
            desktop.action(crate::desktop::Action::Quit, &ctx);
            desktop.tick(&ctx, 1);
            assert!(!desktop.closed);
        }
        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while desktop.settings.as_ref().unwrap().import.busy() {
            assert!(std::time::Instant::now() < deadline);
            desktop.tick(&ctx, 2);
            std::thread::yield_now();
        }
        desktop.tick(&ctx, 3);
        assert_eq!(desktop.closed, quit);
        assert_eq!(
            ConfigStore::open(root.path().join("settings.json"))
                .unwrap()
                .config()
                .servers()
                .len(),
            1
        );
        if !quit {
            assert_eq!(desktop.configuration.servers().len(), 1);
        }
    }
}
#[test]
fn captured_preview_is_used_after_source_changes_and_no_preview_cannot_commit() {
    let (root, mut s) = settings();
    let source = root.path().join("source");
    std::fs::write(
        &source,
        br#"{"servers":[{"url":"https://captured.example/"}]}"#,
    )
    .unwrap();
    s.import.path = source.to_string_lossy().into_owned();
    assert!(s.inspect_import());
    finish(&mut s);
    std::fs::write(&source, b"externally replaced after preview").unwrap();
    s.import.choices.secrets = false;
    assert!(s.start_import());
    finish(&mut s);
    assert_eq!(s.configuration().servers().len(), 1);
    assert_eq!(
        std::fs::read(&source).unwrap(),
        b"externally replaced after preview"
    );
    assert!(!s.import.start(root.path().join("unused")));
}

#[test]
fn real_widget_actions_cover_inspection_failure_success_and_cancel() {
    use egui_kittest::{Harness, kittest::Queryable};
    let (root, mut s) = settings();
    let source = root.path().join("source");
    std::fs::write(&source,br#"{"servers":[{"url":"https://widget.example/","displayName":"Widget","projects":[{"name":"x","url":"https://widget.example/job/x/","acknowledged":true}]}]}"#).unwrap();
    s.import.path = root.path().join("missing").to_string_lossy().into_owned();
    let mut h = Harness::new_ui_state(
        |ui, s: &mut ControllerSettings| {
            s.show(ui);
        },
        s,
    );
    h.get_by_label("Import original settings…").click();
    h.run();
    h.get_by_label("Inspect file").click();
    h.run();
    finish(h.state_mut());
    h.run();
    assert_eq!(h.state().import.error, Some(Error::Source));
    h.state_mut().import.path = source.to_string_lossy().into_owned();
    h.get_by_label("Inspect file").click();
    h.run();
    finish(h.state_mut());
    h.run();
    h.get_by_label("Source file path").focus();
    h.run();
    h.get_by_label("Source file path").type_text("-changed");
    h.run();
    assert!(h.state().import.preview.is_none());
    h.state_mut().import.path = source.to_string_lossy().into_owned();
    h.get_by_label("Inspect file").click();
    h.run();
    finish(h.state_mut());
    h.run();
    h.get_by_label("Confirm import").click();
    h.run();
    finish(h.state_mut());
    h.run();
    assert_eq!(h.state().configuration().servers().len(), 1);
    assert!(h.state().import.error.is_none());
    h.get_by_label("Cancel import").click();
    h.run();
    assert!(!h.state().import.opened);
}

#[test]
fn format_choice_is_unavailable_during_owned_inspection_and_commit() {
    use crate::legacy_import::SourceFormat;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::{Harness, kittest::Queryable};
    for commit in [false, true] {
        let (_root, mut s) = settings();
        let release = blocked(&mut s, commit);
        let mut h = Harness::new_ui_state(
            |ui, s: &mut ControllerSettings| {
                s.show(ui);
            },
            s,
        );
        if commit {
            assert!(h.query_by_label("Legacy properties").is_none());
            assert!(h.query_by_label("Original JSON").is_none());
        } else {
            assert!(
                h.get_by_label("Legacy properties")
                    .accesskit_node()
                    .is_disabled()
            );
            assert!(
                h.get_by_label("Original JSON")
                    .accesskit_node()
                    .is_disabled()
            );
            h.get_by_label("Legacy properties").click_accesskit();
            h.run();
            assert_eq!(h.state().import.source_format, SourceFormat::Json);
        }
        release.send(()).unwrap();
        finish(h.state_mut());
    }
}

#[test]
fn changing_formats_discards_captured_candidates_and_properties_notices_are_reviewable() {
    use crate::legacy_import::SourceFormat;
    use egui_kittest::{Harness, kittest::Queryable};
    let (root, mut s) = settings();
    let source = root.path().join("jenkins.properties");
    std::fs::write(&source,b"servers.count=1\nservers[0].url=https://legacy-widget.example/\nservers[0].displayName=Old\nservers[0].displayName=Legacy widget\ngeneral.RefreshTimeInSeconds=27\nunknown.secret=private-value\n").unwrap();
    s.import.path = source.to_string_lossy().into_owned();
    let mut h = Harness::new_ui_state(
        |ui, s: &mut ControllerSettings| {
            s.show(ui);
        },
        s,
    );
    h.get_by_label("Import original settings…").click();
    h.run();
    h.get_by_label("Legacy properties").click();
    h.run();
    assert_eq!(h.state().import.source_format, SourceFormat::Properties);
    h.get_by_label("Inspect file").click();
    h.run();
    finish(h.state_mut());
    h.run();
    assert!(h.query_by_label("Legacy widget").is_some());
    assert!(h.query_by_label("Refresh interval: 27 seconds").is_some());
    assert!(
        h.query_by_label_contains("Repeated legacy properties: 1")
            .is_some()
    );
    assert!(
        h.query_by_label_contains("Unrecognized legacy properties: 1")
            .is_some()
    );
    assert!(h.query_by_label_contains("unknown.secret").is_none());
    assert!(h.query_by_label_contains("private-value").is_none());
    h.get_by_label("Original JSON").click();
    h.run();
    assert!(h.state().import.preview.is_none());
    assert!(h.query_by_label("Confirm import").is_none());
    h.get_by_label("Inspect file").click();
    h.run();
    finish(h.state_mut());
    h.run();
    assert!(h.query_by_label_contains("The source is invalid").is_some());
    h.get_by_label("Legacy properties").click();
    h.run();
    h.get_by_label("Inspect file").click();
    h.run();
    finish(h.state_mut());
    h.run();
    h.get_by_label("Confirm import").click();
    h.run();
    finish(h.state_mut());
    h.run();
    assert_eq!(h.state().configuration().servers().len(), 1);
}

#[test]
fn uncertain_import_retains_settings_and_error_when_either_page_is_requested() {
    use egui_kittest::{Harness, kittest::Queryable};
    let (_root, mut s) = settings();
    s.store.suspend();
    s.import.committing = true;
    s.import.opened = true;
    s.import.error = Some(Error::Worker);
    let mut desktop = crate::desktop::Desktop::new(
        Configuration::default(),
        Box::new(FinishedMonitor),
        Box::new(NoTray),
    );
    desktop.settings = Some(s);
    let mut h = Harness::new_ui_state(|ui, d: &mut crate::desktop::Desktop| d.show(ui), desktop);
    for destination in [
        crate::desktop::Action::About,
        crate::desktop::Action::Settings,
    ] {
        h.state_mut().action(destination, &egui::Context::default());
        h.run();
        assert!(h.state().visible && h.state().settings_open);
        assert!(h.query_by_label("Session diagnostics").is_none());
        assert_eq!(
            h.state().settings.as_ref().unwrap().import.error,
            Some(Error::Worker)
        );
        assert!(h.state().settings.as_ref().unwrap().import.committing());
    }
    h.get_by_label("About").click();
    h.run();
    assert!(h.state().settings_open);
    assert!(h.query_by_label("Session diagnostics").is_none());
}

#[test]
fn ordinary_page_navigation_discards_uncommitted_import_inspection() {
    for destination in [
        crate::desktop::Action::Settings,
        crate::desktop::Action::About,
    ] {
        let (root, mut s) = settings();
        let release = blocked(&mut s, false);
        let mut desktop = crate::desktop::Desktop::new(
            Configuration::default(),
            Box::new(FinishedMonitor),
            Box::new(NoTray),
        );
        desktop.settings = Some(s);
        desktop.action(destination, &egui::Context::default());
        let s = desktop.settings.as_mut().unwrap();
        assert!(!s.import.opened);
        release.send(()).unwrap();
        finish(s);
        assert!(s.import.preview.is_none());
        assert!(!root.path().join("settings.json").exists());
    }
}
