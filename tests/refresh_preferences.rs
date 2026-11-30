use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore, Configuration},
    desktop::settings::ControllerSettings,
};
use serde_json::json;
use std::{fs, time::Duration};

#[test]
fn interval_defaults_validation_restart_and_old_files_are_lossless() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut c = Configuration::default();
    assert_eq!(c.refresh_interval_seconds(), 15);
    for seconds in [0, 1_000_001, u64::MAX] {
        assert_eq!(
            c.set_refresh_interval_seconds(seconds),
            Err(ConfigError::InvalidRefreshInterval)
        );
        assert_eq!(c.refresh_interval_seconds(), 15);
    }
    for seconds in [1, 15, 1_000_000] {
        c.set_refresh_interval_seconds(seconds).unwrap();
        assert_eq!(c.refresh_interval_seconds(), seconds);
    }
    for document in [
        json!({"version":1,"servers":[]}),
        json!({"version":2,"servers":[],"notifications":{"enabled":true,"muted":[]}}),
    ] {
        let bytes = document.to_string();
        fs::write(&path, &bytes).unwrap();
        let mut store = ConfigStore::open(&path).unwrap();
        assert_eq!(store.config().refresh_interval_seconds(), 15);
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
        store
            .update(|c| {
                c.add_server("https://ci.example/", "CI")?;
                c.set_refresh_interval_seconds(1_000_000)
            })
            .unwrap();
        let loaded = ConfigStore::open(&path).unwrap();
        assert_eq!(loaded.config(), store.config());
        let value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(value["refresh_interval_seconds"], 1_000_000);
    }
    for value in [
        json!(0),
        json!(1_000_001),
        json!(-1),
        json!(1.5),
        json!("15"),
        json!(null),
        json!(u64::MAX),
    ] {
        let document = json!({"version":2,"servers":[],"notifications":{"enabled":true,"muted":[]},"refresh_interval_seconds":value}).to_string();
        fs::write(&path, &document).unwrap();
        assert!(ConfigStore::open(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), document);
    }
}

#[test]
fn widgets_validate_noop_and_retry_saving_without_losing_controller_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|c| c.add_server("https://ci.example/", "CI"))
        .unwrap();
    let mut editor = ControllerSettings::open(&path).unwrap();
    editor.name = "Unsaved name".into();
    editor.url = "https://unsaved.example/".into();
    let mut h = Harness::builder().with_size([1100., 1800.]).build_ui_state(
        |ui, s: &mut ControllerSettings| {
            s.show(ui);
        },
        editor,
    );
    let bytes = fs::read(&path).unwrap();
    h.get_by_label("General").click_accesskit();
    h.run();
    h.get_by_label("Save refresh interval").click();
    h.run();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    for invalid in ["0", "1000001", "1.5", "-1", "", "nonsense"] {
        h.state_mut().refresh_interval = invalid.into();
        h.run();
        h.get_by_label("Save refresh interval").click();
        h.run();
        assert!(
            h.query_by_label("Enter a whole number of seconds from 1 to 1000000.")
                .is_some()
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    h.state_mut().refresh_interval.clear();
    h.run();
    h.get_by_label("Refresh interval (seconds)").click();
    h.get_by_label("Refresh interval (seconds)").type_text("27");
    h.run();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    h.run();
    h.get_by_label("Save refresh interval").click();
    h.run();
    assert_eq!(h.state().configuration().refresh_interval_seconds(), 15);
    assert_eq!(h.state().refresh_interval, "27");
    assert!(
        h.query_by_label_contains("Unable to save settings.")
            .is_some()
    );
    fs::remove_dir(&path).unwrap();
    fs::write(&path, bytes).unwrap();
    h.get_by_label("Save refresh interval").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(eframe::egui::Event::Key {
            key: eframe::egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: eframe::egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
    assert_eq!(h.state().configuration().refresh_interval_seconds(), 27);
    assert_eq!(h.state().name, "Unsaved name");
    assert_eq!(h.state().url, "https://unsaved.example/");
    assert_eq!(
        ConfigStore::open(&path).unwrap().config(),
        h.state().configuration()
    );
    assert!(h.state().refresh_error.is_none());
    let bytes = fs::read(&path).unwrap();
    // A same-value save must not attempt replacement, even if it would fail.
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    h.get_by_label("Save refresh interval").click();
    h.run();
    assert!(h.state().refresh_error.is_none());
    fs::remove_dir(&path).unwrap();
    fs::write(&path, bytes).unwrap();
}

#[test]
fn custom_delay_uses_completion_time_and_saturates() {
    use rusty_jenkins_tray::polling::next_refresh_delay;
    assert_eq!(
        next_refresh_delay(
            Duration::from_secs(10),
            Duration::from_secs(12),
            Duration::from_secs(7)
        ),
        Duration::from_secs(5)
    );
    assert_eq!(
        next_refresh_delay(
            Duration::from_secs(10),
            Duration::from_secs(20),
            Duration::from_secs(7)
        ),
        Duration::ZERO
    );
    assert_eq!(
        next_refresh_delay(Duration::MAX, Duration::MAX, Duration::from_secs(7)),
        Duration::ZERO
    );
}
