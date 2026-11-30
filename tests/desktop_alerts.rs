use rusty_jenkins_tray::{
    BuildResult,
    alerts::{AlertMessage, DeliverySettings, escape_xml},
    config::{ConfigError, ConfigStore},
    notifications::{Notification, NotificationKind},
    polling::JobKey,
};
#[test]
fn delivery_preferences_default_off_persist_and_reject_malformed_documents() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    for version in [1, 2] {
        let mut value = serde_json::json!({"version":version,"servers":[]});
        if version == 2 {
            value["notifications"] = serde_json::json!({"enabled":true,"muted":[]});
        }
        let bytes = serde_json::to_vec(&value).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let mut store = ConfigStore::open(&path).unwrap();
        assert_eq!(store.config().delivery(), &DeliverySettings::default());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        store
            .update(|c| {
                c.set_delivery(DeliverySettings {
                    enabled: true,
                    sound: true,
                });
                Ok(())
            })
            .unwrap();
        assert_eq!(
            ConfigStore::open(&path).unwrap().config().delivery(),
            &DeliverySettings {
                enabled: true,
                sound: true
            }
        );
    }
    let good: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    for delivery in [
        serde_json::json!({"enabled":"yes","sound":true}),
        serde_json::json!({"enabled":true}),
        serde_json::json!({"enabled":true,"sound":false,"extra":0}),
        serde_json::Value::Null,
    ] {
        let mut bad = good.clone();
        bad["delivery"] = delivery;
        let bytes = serde_json::to_vec(&bad).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        assert!(matches!(
            ConfigStore::open(&path),
            Err(ConfigError::InvalidDocument)
        ));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
}
#[test]
fn payload_is_bounded_readable_and_omits_urls_and_descriptions() {
    let event = Notification {
        key: JobKey {
            controller: "https://secret.example/jenkins/".into(),
            relative_url: "job/api/".into(),
        },
        path: vec!["Team\n\0".into(), "branch🔧".repeat(100)],
        build_number: 42,
        result: BuildResult::Failed,
        kind: NotificationKind::Regressed,
    };
    let message = AlertMessage::from_event(&event, "Production CI", true);
    assert_eq!(message.title, "Build regressed");
    assert!(message.body.starts_with("Production CI · #42 · Team"));
    assert!(message.body.chars().count() <= 240);
    assert!(!message.body.chars().any(char::is_control));
    assert!(!message.body.contains("secret.example"));
    assert!(message.sound);
    let test = AlertMessage::test(false);
    assert!(!test.sound);
    assert!(test.body.contains("test"));
    assert_eq!(escape_xml("<&>\"'🔧"), "&lt;&amp;&gt;&quot;&apos;🔧");
}
#[test]
fn delivery_widgets_persist_sound_choice_and_roll_back_storage_failure() {
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };
    use rusty_jenkins_tray::desktop::settings::ControllerSettings;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let settings = ControllerSettings::open(&path).unwrap();
    let mut h = Harness::builder()
        .with_size(eframe::egui::vec2(1000., 1600.))
        .build_ui_state(
            |ui, s: &mut ControllerSettings| {
                s.show(ui);
            },
            settings,
        );
    h.get_by_label("Notifications").click_accesskit();
    h.run();
    assert!(
        !h.get_by_label("Play notification sound")
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label("Play notification sound").click();
    h.run();
    assert!(!h.state().configuration().delivery().enabled);
    assert!(h.state().configuration().delivery().sound);
    h.get_by_label("Show desktop alerts").click();
    h.run();
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().delivery(),
        &DeliverySettings {
            enabled: true,
            sound: true
        }
    );
    h.get_by_label("Show desktop alerts").click();
    h.run();
    assert!(h.state().configuration().delivery().sound);
    let committed = h.state().configuration().clone();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    h.get_by_label("Show desktop alerts").click();
    h.run();
    assert_eq!(h.state().configuration(), &committed);
    assert!(
        h.query_by_label("Unable to save settings. Check the settings file and try again.")
            .is_some()
    );
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, bytes).unwrap();
    h.get_by_label("Show desktop alerts").click();
    h.run();
    assert!(h.state().configuration().delivery().enabled);
}
#[test]
fn windows_toast_escapes_content_and_sets_explicit_audio() {
    use rusty_jenkins_tray::alerts::toast_xml;
    for sound in [false, true] {
        let xml = toast_xml(&AlertMessage {
            title: "<script>".into(),
            body: "x&y\"'".into(),
            sound,
        });
        assert!(xml.contains("&lt;script&gt;"));
        assert!(xml.contains("x&amp;y&quot;&apos;"));
        assert_eq!(xml.contains("silent=\"true\""), !sound);
        assert_eq!(xml.contains("Notification.Default"), sound);
    }
}
#[test]
fn toast_payload_replaces_xml_forbidden_unicode_and_control_characters() {
    use rusty_jenkins_tray::alerts::toast_xml;
    let xml = toast_xml(&AlertMessage {
        title: "Build\0\u{fffe}".into(),
        body: "API\u{ffff}\t🔧".into(),
        sound: false,
    });
    assert!(xml.contains("Build  "));
    assert!(xml.contains("API  🔧"));
    assert!(!xml.contains(['\0', '\u{fffe}', '\u{ffff}', '\t']));
}
