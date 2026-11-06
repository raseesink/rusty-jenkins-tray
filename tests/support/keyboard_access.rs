use super::*;

fn event(key: egui::Key, modifiers: egui::Modifiers, pressed: bool, repeat: bool) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat,
        modifiers,
    }
}
fn primary_modifiers() -> [egui::Modifiers; 2] {
    [
        egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        },
        egui::Modifiers {
            mac_cmd: true,
            command: true,
            ..Default::default()
        },
    ]
}
fn harness() -> (Harness<'static, Desktop>, Rc<RefCell<MonitorState>>) {
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates.push(update(0));
    desktop.tick(&egui::Context::default(), 0);
    (
        Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop),
        monitor,
    )
}

#[test]
fn refresh_shortcuts_are_single_nonrepeated_requests_and_share_button_admission() {
    let (mut h, monitor) = harness();
    let mut count = 0;
    for (key, modifiers) in [
        (egui::Key::F5, egui::Modifiers::NONE),
        (egui::Key::R, primary_modifiers()[0]),
        (egui::Key::R, primary_modifiers()[1]),
    ] {
        h.input_mut()
            .events
            .push(event(key, modifiers, true, false));
        h.run();
        count += 1;
        assert_eq!(monitor.borrow().refreshes, count);
        h.input_mut().events.push(event(key, modifiers, true, true));
        h.run();
        h.input_mut()
            .events
            .push(event(key, modifiers, false, false));
        h.run();
        assert_eq!(monitor.borrow().refreshes, count);
    }
    for (key, modifiers) in [
        (egui::Key::R, egui::Modifiers::NONE),
        (egui::Key::F5, egui::Modifiers::CTRL),
        (egui::Key::F5, egui::Modifiers::SHIFT),
        (
            egui::Key::R,
            egui::Modifiers::COMMAND | egui::Modifiers::ALT,
        ),
        (
            egui::Key::R,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    ] {
        h.input_mut()
            .events
            .push(event(key, modifiers, true, false));
        h.run();
        assert_eq!(monitor.borrow().refreshes, count);
    }
    h.get_by_label("Refresh").click_accesskit();
    h.input_mut().events.extend([
        event(egui::Key::F5, egui::Modifiers::NONE, true, false),
        event(egui::Key::R, primary_modifiers()[0], true, false),
    ]);
    h.run();
    assert_eq!(monitor.borrow().refreshes, count + 1);
    assert_eq!(h.state().report.as_ref().unwrap(), &update(0).report);
    assert!(h.state().activity.is_empty());
    assert_eq!(h.state().configuration, config());
}

#[test]
fn find_preserves_query_and_escape_clears_only_focused_search_at_minimum_size() {
    for dark in [false, true] {
        for modifiers in primary_modifiers() {
            let (mut desktop, _, _) = setup(config());
            desktop.dark = dark;
            desktop.search = "API".into();
            let mut h = Harness::builder()
                .with_size([640., 420.])
                .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
            h.key_press_modifiers(modifiers, egui::Key::F);
            h.run();
            assert!(h.get_by_label("Search jobs").is_focused());
            assert_eq!(h.state().search, "API");
            let rect = h.get_by_label("Search jobs").rect();
            assert!(rect.top() >= 0. && rect.bottom() <= 420.);
            h.key_press(egui::Key::Escape);
            h.run();
            assert!(h.state().search.is_empty());
            assert!(!h.get_by_label("Search jobs").is_focused());
            h.state_mut().search = "unchanged".into();
            h.run();
            h.key_press(egui::Key::Escape);
            h.run();
            assert_eq!(h.state().search, "unchanged");
        }
    }
}

#[test]
fn navigation_hidden_unfocused_shutdown_and_other_pages_own_keyboard() {
    for target in [
        "Settings",
        "About",
        "Hide to tray",
        "Quit",
        "unfocused",
        "hidden",
        "quitting",
        "settings page",
        "about page",
    ] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let (desktop, monitor, _) = removal_desktop(&path);
        let mut h = Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
        h.state_mut().search = "API".into();
        h.run();
        match target {
            "unfocused" => h.input_mut().focused = false,
            "hidden" => h
                .state_mut()
                .action(Action::Hide, &egui::Context::default()),
            "quitting" => h
                .state_mut()
                .action(Action::Quit, &egui::Context::default()),
            "settings page" => {
                h.get_by_label("Settings").click();
                h.run();
            }
            "about page" => {
                h.get_by_label("About").click();
                h.run();
            }
            label => h.get_by_label(label).click_accesskit(),
        }
        let saved = std::fs::read(&path).unwrap();
        let report = h.state().report.clone();
        let activity = h.state().activity.clone();
        h.input_mut().events.extend([
            event(egui::Key::F5, egui::Modifiers::NONE, true, false),
            event(egui::Key::F, primary_modifiers()[0], true, false),
        ]);
        h.run();
        assert_eq!(monitor.borrow().refreshes, 0, "{target}");
        assert_eq!(h.state().search, "API");
        assert_eq!(h.state().report, report);
        assert_eq!(h.state().activity, activity);
        assert_eq!(std::fs::read(&path).unwrap(), saved);
        if let Some(search) = h.query_by_label("Search jobs") {
            assert!(!search.is_focused(), "{target}");
        }
    }
}

#[test]
fn existing_and_new_job_dialogs_prevent_monitor_shortcuts() {
    for dialog in ["abort", "queue", "options"] {
        for new in [false, true] {
            let (mut h, monitor, started, release) = build_harness(Ok(()));
            let key = update(0).report.jobs.pop_first().unwrap().0;
            monitor.borrow_mut().updates.push(queued_update(42));
            h.state_mut().tick(&egui::Context::default(), 0);
            h.run();
            if dialog == "options" {
                let vault = rusty_jenkins_tray::credentials::CredentialVault::with_store(
                    keyring_core::mock::Store::new().unwrap(),
                );
                h.state_mut().builds.as_mut().unwrap().options.attach(
                    rusty_jenkins_tray::desktop::authentication::CommandWorker::spawn(Box::new(
                        vault,
                    )),
                );
                h.run();
                h.get_by_label("Build options").click_accesskit();
            } else if new {
                h.get_by_label(if dialog == "abort" {
                    "Abort build"
                } else {
                    "Cancel queued build"
                })
                .click_accesskit();
            } else if dialog == "abort" {
                h.state_mut().begin_abort(&key).unwrap();
            } else {
                h.state_mut().begin_cancel_queue(&key).unwrap();
            }
            if !new {
                h.run();
            }
            h.state_mut().search = "API".into();
            h.input_mut().events.extend([
                event(egui::Key::F5, egui::Modifiers::NONE, true, false),
                event(egui::Key::F, primary_modifiers()[1], true, false),
                event(egui::Key::Escape, egui::Modifiers::NONE, true, false),
            ]);
            h.run();
            assert_eq!(monitor.borrow().refreshes, 0, "{dialog} new={new}");
            assert_eq!(h.state().search, "API");
            assert!(!h.get_by_label("Search jobs").is_focused());
            assert!(started.try_recv().is_err());
            assert!(
                h.query_by_label(match dialog {
                    "abort" => "Confirm abort",
                    "queue" => "Confirm cancellation",
                    _ => "Close build options",
                })
                .is_some()
            );
            let _ = release.send(());
        }
    }
}

#[test]
fn refresh_button_remains_operable_while_job_dialog_owns_shortcuts() {
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    h.state_mut().builds.as_mut().unwrap().options.open = true;
    h.run();
    h.get_by_label("Refresh").click_accesskit();
    h.input_mut()
        .events
        .push(event(egui::Key::F5, egui::Modifiers::NONE, true, false));
    h.run();
    assert_eq!(monitor.borrow().refreshes, 1);
    assert!(h.query_by_label("Close build options").is_some());
    assert!(started.try_recv().is_err());
    let _ = release.send(());
}

#[test]
fn modified_find_escape_and_mixed_primary_modifiers_do_not_change_search() {
    let (mut h, monitor) = harness();
    h.state_mut().search = "API".into();
    h.run();
    for modifiers in [
        egui::Modifiers::NONE,
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Modifiers::COMMAND | egui::Modifiers::ALT,
        egui::Modifiers {
            ctrl: true,
            mac_cmd: true,
            command: true,
            ..Default::default()
        },
    ] {
        h.input_mut()
            .events
            .push(event(egui::Key::F, modifiers, true, false));
        h.run();
        assert!(!h.get_by_label("Search jobs").is_focused());
    }
    h.key_press_modifiers(primary_modifiers()[0], egui::Key::F);
    h.run();
    for modifiers in [
        egui::Modifiers::CTRL,
        egui::Modifiers::SHIFT,
        egui::Modifiers::ALT,
    ] {
        h.input_mut()
            .events
            .push(event(egui::Key::Escape, modifiers, true, false));
        h.run();
        assert_eq!(h.state().search, "API");
    }
    h.input_mut().events.extend([
        event(egui::Key::Escape, egui::Modifiers::NONE, true, false),
        event(egui::Key::F, primary_modifiers()[0], true, false),
    ]);
    h.run();
    assert_eq!(h.state().search, "API");
    assert!(h.get_by_label("Search jobs").is_focused());
    assert_eq!(monitor.borrow().refreshes, 0);
}
