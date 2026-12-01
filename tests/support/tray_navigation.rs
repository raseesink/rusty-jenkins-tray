use super::*;

#[test]
fn tray_pages_reveal_existing_session_preserve_drafts_and_return_to_origin() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let (mut desktop, monitor, tray) = removal_desktop(&path);
    desktop.search = "API".into();
    desktop.settings.as_mut().unwrap().name = "Unsent server draft".into();
    let bytes = std::fs::read(&path).unwrap();
    let report = desktop.report.clone();
    let ctx = egui::Context::default();
    desktop.action(Action::Hide, &ctx);
    tray.borrow_mut().actions.push(Action::Settings);
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| desktop.tick(ui.ctx(), 0));
    assert!(desktop.visible && desktop.settings_open);
    let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
    assert!(commands.contains(&egui::ViewportCommand::Visible(true)));
    assert!(commands.contains(&egui::ViewportCommand::Focus));
    output.textures_delta.clear();
    let mut h = Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    assert!(h.query_by_label("Save server").is_some());
    h.state_mut().action(Action::About, &ctx);
    h.run();
    assert!(h.query_by_label("Session diagnostics").is_some());
    h.get_by_label("Back").click();
    h.run();
    assert!(h.query_by_label("Save server").is_some());
    h.state_mut().action(Action::About, &ctx);
    h.run();
    h.state_mut().action(Action::Settings, &ctx);
    h.run();
    assert!(h.query_by_label("Session diagnostics").is_none());
    h.get_by_label("Back to monitor").click();
    h.run();
    h.state_mut().action(Action::About, &ctx);
    h.run();
    h.get_by_label("Back").click();
    h.run();
    assert!(h.query_by_label("Search jobs").is_some());
    assert_eq!(
        h.state().settings.as_ref().unwrap().name,
        "Unsent server draft"
    );
    assert_eq!(h.state().search, "API");
    assert_eq!(h.state().report, report);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn unavailable_settings_and_shutdown_do_not_open_an_unusable_page() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    desktop.action(Action::Hide, &ctx);
    tray.borrow_mut().actions.push(Action::Settings);
    desktop.tick(&ctx, 0);
    assert!(desktop.visible && !desktop.settings_open);
    let mut h = Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    assert!(h.query_by_label("Search jobs").is_some());
    h.state_mut().action(Action::Hide, &ctx);
    h.state_mut().action(Action::About, &ctx);
    h.run();
    assert!(h.state().visible);
    assert!(h.query_by_label("Session diagnostics").is_some());
    h.state_mut().action(Action::Settings, &ctx);
    h.run();
    assert!(h.query_by_label("Session diagnostics").is_some());
    h.state_mut().action(Action::Hide, &ctx);
    h.state_mut().action(Action::Quit, &ctx);
    h.state_mut().action(Action::Settings, &ctx);
    h.state_mut().action(Action::About, &ctx);
    h.run();
    assert!(!h.state().visible);
    assert!(!h.state().settings_open);
    assert!(h.query_by_label("Session diagnostics").is_none());
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(monitor.borrow().stops, 1);
}

fn attach_settings(h: &mut Harness<Desktop>, path: &Path) {
    rusty_jenkins_tray::config::ConfigStore::open(path)
        .unwrap()
        .update(|c| {
            *c = h.state().configuration.clone();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(path).unwrap());
}
#[test]
fn accepted_build_survives_navigation_while_sensitive_and_unsent_state_is_dismissed() {
    for destination in [Action::Settings, Action::About] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let (mut h, monitor, started, release) = build_harness(Ok(()));
        attach_settings(&mut h, &path);
        let key = update(0).report.jobs.pop_first().unwrap().0;
        h.state_mut().request_build(key.clone()).unwrap();
        assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
        let s = h.state_mut().settings.as_mut().unwrap();
        s.select(&key.controller);
        s.request_remove();
        s.authentication.token.push_str("private-draft");
        let options = &mut h.state_mut().builds.as_mut().unwrap().options;
        options.open = true;
        options.token.push_str("private-build-token");
        options.cause.push_str("unsent-cause");
        h.state_mut().action(destination, &egui::Context::default());
        h.run();
        assert!(
            h.state()
                .settings
                .as_ref()
                .unwrap()
                .authentication
                .token
                .is_empty()
        );
        let builds = h.state().builds.as_ref().unwrap();
        assert!(
            !builds.options.open
                && builds.options.token.is_empty()
                && builds.options.cause.is_empty()
        );
        assert_eq!(builds.pending_key(), Some(&key));
        assert_eq!(monitor.borrow().refreshes, 0);
        assert!(h.query_by_label("Confirm removal").is_none());
        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while h.state().builds.as_ref().unwrap().pending_key().is_some() {
            assert!(std::time::Instant::now() < deadline);
            h.state_mut().tick(&egui::Context::default(), 0);
            std::thread::yield_now();
        }
        assert_eq!(h.state().builds.as_ref().unwrap().last, Some((key, Ok(()))));
        assert_eq!(monitor.borrow().refreshes, 1);
    }
}

#[test]
fn settings_navigation_wins_over_same_frame_new_monitor_actions() {
    for label in [
        "Run build",
        "Stop monitoring",
        "Abort build",
        "Cancel queued build",
        "Build options",
        "Refresh",
        "Cancel refresh",
    ] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let (mut h, monitor, started, release) = build_harness(Ok(()));
        attach_settings(&mut h, &path);
        let vault = rusty_jenkins_tray::credentials::CredentialVault::with_store(
            keyring_core::mock::Store::new().unwrap(),
        );
        h.state_mut().builds.as_mut().unwrap().options.attach(
            rusty_jenkins_tray::desktop::authentication::CommandWorker::spawn(Box::new(vault)),
        );
        monitor.borrow_mut().updates.push(queued_update(42));
        h.state_mut().tick(&egui::Context::default(), 0);
        h.run();
        let bytes = std::fs::read(&path).unwrap();
        click_together(&mut h, &["Settings", label]);
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::F5,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run();
        assert!(h.state().settings_open);
        assert!(started.try_recv().is_err(), "{label}");
        assert_eq!(monitor.borrow().refreshes, 0, "{label}");
        assert_eq!(monitor.borrow().cancels, 0, "{label}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert!(
            h.state()
                .builds
                .as_ref()
                .unwrap()
                .options
                .target()
                .is_none()
        );
        h.get_by_label("Back to monitor").click();
        h.run();
        assert!(h.query_by_label("Confirm abort").is_none());
        assert!(h.query_by_label("Confirm cancellation").is_none());
        let _ = release.send(());
    }
}

#[test]
fn page_navigation_discards_same_frame_acknowledgement_changes() {
    for page in ["Settings", "About"] {
        for label in [
            "Acknowledge project",
            "Acknowledge build",
            "Clear acknowledgement",
        ] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("settings.json");
            let (mut desktop, monitor, _) = removal_desktop(&path);
            if label == "Clear acknowledgement" {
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
            }
            let config = desktop.configuration.clone();
            let status = desktop.status();
            let bytes = std::fs::read(&path).unwrap();
            let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
            click_together(&mut h, &[page, label]);
            h.run();
            assert_eq!(h.state().configuration, config, "{page} {label}");
            assert_eq!(h.state().status(), status, "{page} {label}");
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            assert_eq!(monitor.borrow().refreshes, 0);
        }
    }
}

#[test]
fn same_frame_quit_or_hide_is_not_lost_to_page_navigation() {
    for page in ["Settings", "About"] {
        for terminal in ["Quit", "Hide to tray"] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("settings.json");
            let (desktop, monitor, _) = removal_desktop(&path);
            let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
            click_together(&mut h, &[page, terminal]);
            h.run();
            if terminal == "Quit" {
                assert_eq!(monitor.borrow().stops, 1, "{page}");
            } else {
                assert!(!h.state().visible, "{page}");
            }
            assert_eq!(monitor.borrow().refreshes, 0);
        }
    }
}

pub(super) fn click_together(h: &mut Harness<Desktop>, labels: &[&str]) {
    // Node click_accesskit queues separate steps. Raw events are required to
    // exercise more than one activation within a single application frame.
    let events: Vec<_> = labels
        .iter()
        .map(|label| {
            let (target_node, target_tree) = h.get_by_label(label).accesskit_node().locate();
            egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_node,
                target_tree,
                data: None,
            })
        })
        .collect();
    h.input_mut().events.extend(events);
}

#[test]
fn tray_navigation_keeps_a_public_import_commit_visible_until_it_publishes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let source = root.path().join("legacy.json");
    let original = br#"{"servers":[{"url":"https://imported.example/"}]}"#;
    std::fs::write(&source, original).unwrap();
    let (desktop, monitor, _) = removal_desktop(&path);
    let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    h.state_mut()
        .action(Action::Settings, &egui::Context::default());
    h.run();
    h.get_by_label("General").click_accesskit();
    h.run();
    let settings = h.state_mut().settings.as_mut().unwrap();
    settings.import.path = source.to_string_lossy().into_owned();
    assert!(settings.inspect_import());
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while settings.import.busy() {
        assert!(std::time::Instant::now() < deadline);
        settings.poll_import();
        std::thread::yield_now();
    }
    assert!(settings.start_import());
    h.run();
    // The accepted worker may finish, but its result has not been published;
    // page routing must continue to expose the captured commit state.
    for destination in [Action::About, Action::Settings, Action::DisplayBuildStatus] {
        h.state_mut().action(destination, &egui::Context::default());
        h.run();
        assert!(h.state().visible && h.state().settings_open);
        assert!(h.state().settings.as_ref().unwrap().import.committing());
        assert!(h.query_by_label("Session diagnostics").is_none());
        assert!(h.query_by_label("Build status").is_none());
        assert!(h.query_by_label("General").is_none());
        assert!(
            h.get_by_label("Back to monitor")
                .accesskit_node()
                .is_disabled()
        );
    }
    assert_eq!(monitor.borrow().refreshes, 0);
    while h.state().settings.as_ref().unwrap().import.busy() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 0);
        std::thread::yield_now();
    }
    h.run();
    assert!(h.query_by_label("Import completed.").is_some());
    assert!(
        h.state()
            .configuration
            .servers()
            .contains_key("https://imported.example/")
    );
    assert_eq!(monitor.borrow().refreshes, 1);
    assert_eq!(std::fs::read(&source).unwrap(), original);
    h.get_by_label("Cancel import").click_accesskit();
    h.run();
    assert!(h.query_by_label("Save refresh interval").is_some());
}

#[test]
fn settings_categories_are_keyboard_operable_and_remembered_for_native_settings() {
    for dark in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let (mut desktop, monitor, tray) = removal_desktop(&path);
        desktop.dark = dark;
        let bytes = std::fs::read(&path).unwrap();
        let ctx = egui::Context::default();
        desktop.action(Action::Settings, &ctx);
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
        assert!(h.query_by_label("Save server").is_some());
        assert!(h.query_by_label("Record build activity").is_none());
        assert!(h.query_by_label("Save refresh interval").is_none());
        assert_eq!(
            h.get_by_label("Servers and projects")
                .accesskit_node()
                .data()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );

        for (category, visible, hidden) in [
            (
                "Notifications",
                "Record build activity",
                "Save refresh interval",
            ),
            ("General", "Save refresh interval", "Record build activity"),
        ] {
            let button = h.get_by_label(category);
            assert!(h.ctx.content_rect().contains_rect(button.rect()));
            button.focus();
            h.run();
            h.key_press(egui::Key::Enter);
            h.run();
            assert_eq!(
                h.get_by_label(category).accesskit_node().data().toggled(),
                Some(egui::accesskit::Toggled::True)
            );
            assert!(h.query_by_label(visible).is_some());
            assert!(h.query_by_label(hidden).is_none());
            assert!(h.query_by_label("Save server").is_none());
            assert!(h.query_by_label("Import original settings…").is_some());
        }

        let rect = h.get_by_label("General").rect();
        h.get_by_label("Automatically check for updates")
            .scroll_to_me();
        h.run();
        assert_eq!(h.get_by_label("General").rect(), rect);
        h.get_by_label("Back to monitor").click();
        h.run();
        assert!(h.query_by_label("Search jobs").is_some());
        h.state_mut().action(Action::Hide, &ctx);
        tray.borrow_mut().actions.push(Action::Settings);
        h.state_mut().tick(&ctx, 0);
        h.run();
        assert!(h.state().visible);
        assert!(h.query_by_label("Save refresh interval").is_some());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(monitor.borrow().refreshes, 0);
    }
}

#[test]
fn leaving_server_settings_dismisses_credentials_and_removal_but_keeps_connection_drafts() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let (mut desktop, monitor, _) = removal_desktop(&path);
    let bytes = std::fs::read(&path).unwrap();
    desktop.settings_open = true;
    let settings = desktop.settings.as_mut().unwrap();
    assert!(settings.select("https://ci.example/"));
    settings.name = "Unsent display name".into();
    settings.authentication.username.push_str("Unsent account");
    settings.authentication.token.push_str("Unsent token");
    settings.request_remove();
    let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    assert!(h.query_by_label("Confirm removal").is_some());
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    h.get_by_label("Servers and projects").click_accesskit();
    h.run();
    assert!(h.query_by_label("Confirm removal").is_none());
    let settings = h.state().settings.as_ref().unwrap();
    assert_eq!(settings.name, "Unsent display name");
    assert!(settings.authentication.username.is_empty());
    assert!(settings.authentication.token.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn returning_to_monitor_discards_same_frame_settings_actions() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let (mut desktop, monitor, _) = removal_desktop(&path);
    let bytes = std::fs::read(&path).unwrap();
    desktop.settings_open = true;
    let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    h.get_by_label("General").click_accesskit();
    h.run();
    click_together(
        &mut h,
        &["Back to monitor", "Automatically check for updates"],
    );
    h.run();
    assert!(h.query_by_label("Search jobs").is_some());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(monitor.borrow().refreshes, 0);
}
