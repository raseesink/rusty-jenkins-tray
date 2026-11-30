use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore},
    desktop::settings::ControllerSettings,
    notifications::{NotificationKind, NotificationSettings},
};
use serde_json::json;
use std::{collections::BTreeSet, fs};

#[test]
fn keyboard_classification_choice_is_saved_and_failed_changes_roll_back() {
    use eframe::egui;

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    fs::write(
        &path,
        br#"{"version":2,"servers":[],"notifications":{"enabled":true,"muted":[]}}"#,
    )
    .unwrap();
    let editor = ControllerSettings::open(&path).unwrap();
    let mut h = Harness::builder()
        .with_size([960.0, 1000.0])
        .build_ui_state(
            |ui, editor: &mut ControllerSettings| {
                editor.show(ui);
            },
            editor,
        );
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    let choice = "Treat unstable builds as failed for notifications";
    h.get_by_label(choice).focus();
    h.run();
    h.key_press(egui::Key::Space);
    h.run();
    let recorded = |bytes: &[u8]| {
        serde_json::from_slice::<serde_json::Value>(bytes).unwrap()["notifications"]
            ["treat_unstable_as_failed"].as_bool()
    };
    let saved = fs::read(&path).unwrap();
    assert_eq!(recorded(&saved), Some(true));
    assert_eq!(
        ControllerSettings::open(&path)
            .unwrap()
            .configuration()
            .notifications(),
        h.state().configuration().notifications()
    );
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    h.get_by_label(choice).click_accesskit();
    h.run();
    assert!(
        h.query_by_label("Unable to save settings. Check the settings file and try again.")
            .is_some()
    );
    assert_eq!(
        serde_json::to_value(h.state().configuration().notifications()).unwrap()["treat_unstable_as_failed"],
        true
    );
}
#[test]
fn legacy_settings_upgrade_only_after_successful_edit_and_preferences_survive_restart() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let legacy=json!({"version":1,"servers":[{"url":"https://ci.example/","display_name":"CI","selected":[{"relative_url":"job/api/","path":["Platform","API"]}]}]}).to_string();
    fs::write(&path, &legacy).unwrap();
    let mut store = ConfigStore::open(&path).unwrap();
    assert_eq!(
        store.config().notifications(),
        &NotificationSettings::default()
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), legacy);
    let expected = NotificationSettings {
        enabled: false,
        muted: NotificationKind::ALL.into_iter().collect(),
        treat_unstable_as_failed: false,
    };
    store
        .update(|config| {
            config.set_notifications(expected.clone());
            Ok(())
        })
        .unwrap();
    let document: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(document["version"], 2);
    assert_eq!(document["notifications"]["enabled"], false);
    assert_eq!(
        document["notifications"]["muted"],
        json!([
            "started",
            "successful",
            "regressed",
            "fixed",
            "improved",
            "still_failing",
            "still_unstable",
            "aborted"
        ])
    );
    let loaded = ConfigStore::open(&path).unwrap();
    assert_eq!(loaded.config().notifications(), &expected);
    assert_eq!(
        loaded.config().servers()["https://ci.example/"].selected["job/api/"],
        vec!["Platform", "API"]
    );
    for kind in NotificationKind::ALL {
        assert!(!kind.label().is_empty());
        let encoded = serde_json::to_value(kind).unwrap();
        assert_eq!(
            serde_json::from_value::<NotificationKind>(encoded).unwrap(),
            kind
        );
    }
}
#[test]
fn malformed_preferences_and_unknown_versions_are_rejected_without_replacement() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    for value in [
        json!({"version":1,"servers":[],"notifications":null}),
        json!({"version":1,"servers":[],"notifications":{"enabled":true,"muted":[]}}),
        json!({"version":2,"servers":[]}),
        json!({"version":2,"servers":[],"notifications":null}),
        json!({"version":2,"servers":[],"notifications":{"enabled":"yes","muted":[]}}),
        json!({"version":2,"servers":[],"notifications":{"enabled":true,"muted":[],"treat_unstable_as_failed":"yes"}}),
        json!({"version":2,"servers":[],"notifications":{"enabled":true,"muted":["unknown"]}}),
        json!({"version":2,"servers":[],"notifications":{"enabled":true,"muted":[],"token":"secret"}}),
    ] {
        let bytes = value.to_string();
        fs::write(&path, &bytes).unwrap();
        assert_eq!(
            ConfigStore::open(&path).err(),
            Some(ConfigError::InvalidDocument)
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
    }
    fs::write(&path, r#"{"version":99,"servers":[]}"#).unwrap();
    assert_eq!(
        ConfigStore::open(&path).err(),
        Some(ConfigError::UnsupportedVersion)
    );
}
#[test]
fn real_widgets_persist_filters_preserve_disabled_choices_and_roll_back_failed_saves() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let editor = ControllerSettings::open(&path).unwrap();
    let mut harness = Harness::builder()
        .with_size([960.0, 1000.0])
        .build_ui_state(
            |ui, state: &mut ControllerSettings| {
                state.show(ui);
            },
            editor,
        );
    harness.get_by_label("Notifications").click_accesskit();
    harness.run();
    harness.get_by_label("Build started").click();
    harness.run();
    assert!(
        harness
            .state()
            .configuration()
            .notifications()
            .muted
            .contains(&NotificationKind::Started)
    );
    harness.get_by_label("Record build activity").click();
    harness.run();
    assert!(!harness.state().configuration().notifications().enabled);
    harness.get_by_label("Build started").click();
    harness.run();
    assert!(
        harness
            .state()
            .configuration()
            .notifications()
            .muted
            .contains(&NotificationKind::Started)
    );
    harness.get_by_label("Record build activity").click();
    harness.run();
    harness.get_by_label("Build started").click();
    harness.run();
    assert!(
        harness
            .state()
            .configuration()
            .notifications()
            .muted
            .is_empty()
    );
    let saved = harness.state().configuration().clone();
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    harness.get_by_label("Record build activity").click();
    harness.run();
    assert_eq!(harness.state().configuration(), &saved);
    assert!(
        harness
            .query_by_label("Unable to save settings. Check the settings file and try again.")
            .is_some()
    );
    fs::remove_dir(&path).unwrap();
    fs::write(&path, bytes).unwrap();
    harness.get_by_label("Build aborted").click();
    harness.run();
    assert_eq!(
        ConfigStore::open(&path)
            .unwrap()
            .config()
            .notifications()
            .muted,
        BTreeSet::from([NotificationKind::Aborted])
    );
}

#[test]
fn rejected_legacy_edit_preserves_bytes_and_default_preferences() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let original = r#"{"version":1,"servers":[]}"#;
    fs::write(&path, original).unwrap();
    let mut store = ConfigStore::open(&path).unwrap();
    let result: Result<(), ConfigError> = store.update(|configuration| {
        configuration.set_notifications(NotificationSettings {
            enabled: false,
            ..Default::default()
        });
        Err(ConfigError::InvalidSelection)
    });
    assert_eq!(result, Err(ConfigError::InvalidSelection));
    assert_eq!(
        store.config().notifications(),
        &NotificationSettings::default()
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}
