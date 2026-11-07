use super::*;
use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};

#[test]
fn saved_theme_restores_and_keyboard_edits_preserve_monitoring_with_failed_save_rollback() {
    for dark in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let mut configuration = config();
        configuration.set_dark_theme(dark);
        ConfigStore::open(&path)
            .unwrap()
            .update(|c| {
                *c = configuration.clone();
                Ok(())
            })
            .unwrap();
        let (mut desktop, monitor, _) = setup(configuration);
        assert_eq!(desktop.dark, dark);
        desktop.settings = Some(ControllerSettings::open(&path).unwrap());
        desktop.settings.as_mut().unwrap().name = "Retained server draft".into();
        monitor.borrow_mut().updates.push(update(0));
        desktop.tick(&egui::Context::default(), 0);
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
        assert_eq!(
            h.ctx.theme(),
            if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            }
        );
        h.get_by_label("Acknowledge build").click_accesskit();
        h.run();
        let report = h.state().report.clone();
        let activity = h.state().activity.clone();
        let status = h.state().status();
        h.get_by_label("Dark theme").focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();
        assert_eq!(h.state().dark, !dark);
        assert_eq!(
            ConfigStore::open(&path).unwrap().config().dark_theme(),
            !dark
        );
        assert_eq!(h.state().report, report);
        assert_eq!(h.state().activity, activity);
        assert_eq!(h.state().status(), status);
        assert_eq!(monitor.borrow().refreshes, 0);
        assert_eq!(
            h.state().settings.as_ref().unwrap().name,
            "Retained server draft"
        );
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        h.get_by_label("Dark theme").click_accesskit();
        h.run();
        assert_eq!(h.state().dark, !dark);
        assert!(h.query_by_label_contains("Unable to save theme").is_some());
        assert_eq!(h.state().report, report);
        assert_eq!(monitor.borrow().refreshes, 0);
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, bytes).unwrap();
        h.get_by_label("Dark theme").click_accesskit();
        h.run();
        assert_eq!(h.state().dark, dark);
        assert!(h.query_by_label_contains("Unable to save theme").is_none());
        let (restarted, _, _) = setup(ConfigStore::open(&path).unwrap().config().clone());
        let restarted = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), restarted);
        assert_eq!(restarted.state().dark, dark);
        assert_eq!(
            restarted.ctx.theme(),
            if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            }
        );
    }
}

#[test]
fn storeless_checkbox_remains_session_only() {
    let (desktop, _, _) = setup(config());
    let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    h.get_by_label("Dark theme").click_accesskit();
    h.run();
    assert!(h.state().dark);
    assert!(!h.state().configuration.dark_theme());
}

#[test]
fn returning_to_the_saved_theme_does_not_write_or_refresh() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let (mut desktop, monitor, _) = setup(Configuration::default());
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    desktop.dark = true;
    std::fs::create_dir(&path).unwrap();
    let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    h.get_by_label("Dark theme").click_accesskit();
    h.run();
    assert!(!h.state().dark);
    assert_eq!(monitor.borrow().refreshes, 0);
    assert!(h.query_by_label_contains("Unable to save theme").is_none());
    assert!(path.is_dir());
}
