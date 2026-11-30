use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore},
    desktop::settings::ControllerSettings,
};
use std::fs;

#[test]
fn older_documents_default_without_rewrite_and_explicit_boolean_survives_restart() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    for bytes in [
        r#"{"version":1,"servers":[]}"#,
        r#"{"version":2,"servers":[],"notifications":{"enabled":true,"muted":[]}}"#,
    ] {
        fs::write(&path, bytes).unwrap();
        let mut store = ConfigStore::open(&path).unwrap();
        assert!(store.config().automatic_update_checks());
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
        store
            .update(|c| {
                c.add_server("https://ci.example/", "Production")?;
                c.set_automatic_update_checks(false);
                Ok(())
            })
            .unwrap();
        let loaded = ConfigStore::open(&path).unwrap();
        assert!(!loaded.config().automatic_update_checks());
        assert_eq!(loaded.config(), store.config());
    }
    for value in [
        "null",
        "0",
        "\"false\"",
        "[]",
        "{}",
        "true,\"automatic_update_checks\":false",
    ] {
        let bytes = format!(
            r#"{{"version":2,"servers":[],"notifications":{{"enabled":true,"muted":[]}},"automatic_update_checks":{value}}}"#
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
fn checkbox_saves_by_keyboard_and_rolls_back_visibly_when_storage_fails() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut settings = ControllerSettings::open(&path).unwrap();
    settings.name = "Unsaved draft".into();
    assert!(!settings.set_automatic_update_checks(true).unwrap());
    assert!(!path.exists());
    let mut h = Harness::builder()
        .with_size([1000.0, 1600.0])
        .build_ui_state(
            |ui, s: &mut ControllerSettings| {
                s.show(ui);
            },
            settings,
        );
    h.get_by_label("General").click_accesskit();
    h.run();
    h.get_by_label("Automatically check for updates").focus();
    h.run();
    h.key_press(eframe::egui::Key::Space);
    h.run();
    assert!(!h.state().configuration().automatic_update_checks());
    assert!(
        !ConfigStore::open(&path)
            .unwrap()
            .config()
            .automatic_update_checks()
    );
    assert_eq!(h.state().name, "Unsaved draft");
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(!h.state_mut().set_automatic_update_checks(false).unwrap());
    h.get_by_label("Automatically check for updates")
        .click_accesskit();
    h.run();
    assert!(!h.state().configuration().automatic_update_checks());
    assert!(
        h.query_by_label_contains("Unable to save settings.")
            .is_some()
    );
    assert_eq!(h.state().update_error, Some(ConfigError::Storage));
    fs::remove_dir(&path).unwrap();
    fs::write(&path, bytes).unwrap();
    h.get_by_label("Automatically check for updates")
        .click_accesskit();
    h.run();
    assert!(h.state().configuration().automatic_update_checks());
    assert!(
        ConfigStore::open(&path)
            .unwrap()
            .config()
            .automatic_update_checks()
    );
    assert!(h.state().update_error.is_none());
}
