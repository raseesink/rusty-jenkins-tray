use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore},
    desktop::settings::ControllerSettings,
};
use std::fs;
#[test]
fn old_files_default_off_without_rewrite_and_boolean_preference_survives_restart() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    for bytes in [
        r#"{"version":1,"servers":[]}"#,
        r#"{"version":2,"servers":[],"notifications":{"enabled":true,"muted":[]}}"#,
    ] {
        fs::write(&path, bytes).unwrap();
        let mut store = ConfigStore::open(&path).unwrap();
        assert!(!store.config().show_project_display_names());
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
        store
            .update(|c| {
                c.set_show_project_display_names(true);
                Ok(())
            })
            .unwrap();
        assert!(
            ConfigStore::open(&path)
                .unwrap()
                .config()
                .show_project_display_names()
        );
        store
            .update(|c| {
                c.set_show_project_display_names(false);
                Ok(())
            })
            .unwrap();
        assert!(
            !ConfigStore::open(&path)
                .unwrap()
                .config()
                .show_project_display_names()
        );
    }
    for value in [
        "null",
        "0",
        "\"true\"",
        "[]",
        "{}",
        "true,\"show_project_display_names\":false",
    ] {
        let bytes = format!(
            r#"{{"version":2,"servers":[],"notifications":{{"enabled":true,"muted":[]}},"show_project_display_names":{value}}}"#
        );
        fs::write(&path, &bytes).unwrap();
        assert!(matches!(
            ConfigStore::open(&path),
            Err(ConfigError::InvalidDocument)
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
    }
}
#[test]
fn import_flag_is_supported_and_applies_only_with_preference_replacement() {
    let candidate = rusty_jenkins_tray::legacy_import::decode(
        br#"{"servers":[],"generalSettings":{"showProjectDisplayNameInMainUI":true}}"#,
    )
    .unwrap();
    assert!(candidate.configuration.show_project_display_names());
    assert!(candidate.notices.is_empty());
    let mut destination = rusty_jenkins_tray::config::Configuration::default();
    destination
        .merge_import(&candidate.configuration, false)
        .unwrap();
    assert!(!destination.show_project_display_names());
    destination
        .merge_import(&candidate.configuration, true)
        .unwrap();
    assert!(destination.show_project_display_names());
}
#[test]
fn checkbox_is_reachable_by_keyboard_at_minimum_size_and_failed_save_keeps_committed_value() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut settings = ControllerSettings::open(&path).unwrap();
    settings.name = "Unsaved draft".into();
    let mut h = Harness::builder().with_size([640.0, 420.0]).build_ui_state(
        |ui, s: &mut ControllerSettings| {
            s.show(ui);
        },
        settings,
    );
    h.get_by_label("General").click_accesskit();
    h.run();
    assert!(
        h.query_by_label("Use Jenkins project display names")
            .is_some(),
        "missing display-name preference"
    );
    h.get_by_label("Use Jenkins project display names")
        .scroll_to_me();
    h.run();
    h.get_by_label("Use Jenkins project display names").focus();
    h.run();
    h.key_press(eframe::egui::Key::Space);
    h.run();
    assert!(h.state().configuration().show_project_display_names());
    assert!(
        ConfigStore::open(&path)
            .unwrap()
            .config()
            .show_project_display_names()
    );
    assert_eq!(h.state().name, "Unsaved draft");
    let saved = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    h.key_press(eframe::egui::Key::Space);
    h.run();
    assert!(h.state().configuration().show_project_display_names());
    assert!(
        h.query_by_label_contains("Unable to save settings.")
            .is_some()
    );
    fs::remove_dir(&path).unwrap();
    fs::write(&path, saved).unwrap();
    h.key_press(eframe::egui::Key::Space);
    h.run();
    assert!(!h.state().configuration().show_project_display_names());
}

#[test]
fn no_op_and_suspended_writes_leave_the_preference_and_source_choices_intact() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut settings = ControllerSettings::open(&path).unwrap();
    assert!(!settings.set_show_project_display_names(false).unwrap());
    assert!(!path.exists());
    let source = root.path().join("source");
    fs::write(&source, br#"{"servers":[]}"#).unwrap();
    settings.import.path = source.to_string_lossy().into_owned();
    settings.inspect_import();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while settings.import.busy() {
        assert!(std::time::Instant::now() < deadline);
        settings.poll_import();
        std::thread::yield_now();
    }
    assert!(settings.start_import());
    assert_eq!(
        settings.set_show_project_display_names(true),
        Err(ConfigError::Busy)
    );
    assert!(!settings.configuration().show_project_display_names());
    while settings.import.busy() {
        assert!(std::time::Instant::now() < deadline);
        settings.poll_import();
        std::thread::yield_now();
    }
    assert!(!settings.configuration().show_project_display_names());
    assert!(!settings.set_show_project_display_names(false).unwrap());
}
