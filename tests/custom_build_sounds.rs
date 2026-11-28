use rusty_jenkins_tray::{
    BuildResult,
    alerts::{SoundKind, SoundKind::*},
    config::{ConfigError, ConfigStore, Configuration},
    legacy_import::{ImportNotice, decode, decode_properties},
    notifications::{Notification, NotificationKind},
    polling::JobKey,
};

#[test]
fn four_sound_choices_are_durable_and_clear_independently() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let mut store = ConfigStore::open(&file).unwrap();
    assert!(store.config().custom_sounds().is_empty());
    store
        .update(|settings| {
            for kind in SoundKind::PRIORITY {
                settings.set_custom_sound(kind, &format!("/sounds/{kind:?}.WAV"))?;
            }
            Ok(())
        })
        .unwrap();
    let mut store = ConfigStore::open(&file).unwrap();
    assert_eq!(store.config().custom_sounds().len(), 4);
    assert_eq!(
        store.update(|c| c.set_custom_sound(Failed, "relative.wav")),
        Err(ConfigError::InvalidSoundPath)
    );
    assert_eq!(
        store.config().custom_sounds()[&Failed],
        "/sounds/Failed.WAV"
    );
    store.update(|c| c.set_custom_sound(Failed, "")).unwrap();
    assert_eq!(
        ConfigStore::open(&file)
            .unwrap()
            .config()
            .custom_sounds()
            .len(),
        3
    );
}

#[test]
fn legacy_formats_keep_portable_paths_and_replace_only_by_choice() {
    let json = decode(
        br#"{"servers":[],"notificationSettings":{"soundNotifications":true,"failedSoundPath":"C:\\alerts\\fail.wav","fixedSoundPath":"relative.wav","stillFailingSoundPath":"","succeededSoundPath":"/alerts/ok.WAV"}}"#,
    )
    .unwrap();
    assert_eq!(json.configuration.custom_sounds().len(), 2);
    assert!(json.notices.contains(&ImportNotice::CustomSounds));
    assert!(
        !json
            .notices
            .contains(&ImportNotice::SoundRequiresDesktopAlerts)
    );
    let properties = decode_properties(b"sounds.Fixed=C:\\alerts\\fixed.wav").unwrap();
    assert_eq!(
        properties.configuration.custom_sounds()[&Fixed],
        r"C:\alerts\fixed.wav"
    );
    let mut current = Configuration::default();
    current
        .set_custom_sound(StillFailing, "/local/old.wav")
        .unwrap();
    current.merge_import(&json.configuration, false).unwrap();
    assert_eq!(current.custom_sounds()[&StillFailing], "/local/old.wav");
    current.merge_import(&json.configuration, true).unwrap();
    assert_eq!(current.custom_sounds(), json.configuration.custom_sounds());
}

fn event(kind: NotificationKind, result: BuildResult) -> Notification {
    Notification {
        key: JobKey {
            controller: "https://ci.example/".into(),
            relative_url: "job/test/".into(),
        },
        path: vec!["test".into()],
        build_number: 42,
        result,
        kind,
    }
}

#[test]
fn batch_selects_highest_configured_outcome_and_respects_unstable_classification() {
    use NotificationKind as Event;
    let mut c = Configuration::default();
    for kind in [Fixed, Failed, StillFailing] {
        c.set_custom_sound(kind, &format!("/sounds/{kind:?}.wav"))
            .unwrap();
    }
    let events = [
        event(Event::Fixed, BuildResult::Successful),
        event(Event::Regressed, BuildResult::Unstable),
        event(Event::StillFailing, BuildResult::Failed),
        event(Event::Started, BuildResult::Successful),
    ];
    assert_eq!(
        c.custom_sound_for(&events),
        Some("/sounds/StillFailing.wav")
    );
    assert_eq!(c.custom_sound_for(&events[..2]), Some("/sounds/Fixed.wav"));
    assert_eq!(c.custom_sound_for(&events[1..2]), None);
    let mut policy = c.notifications().clone();
    policy.treat_unstable_as_failed = true;
    c.set_notifications(policy);
    assert_eq!(
        c.custom_sound_for(&events[1..2]),
        Some("/sounds/Failed.wav")
    );
    c.set_custom_sound(Succeeded, "D:/sounds/success.wav")
        .unwrap();
    assert_eq!(
        c.custom_sound_for(&[event(Event::Successful, BuildResult::Successful)]),
        Some("D:/sounds/success.wav")
    );
    assert_eq!(
        c.custom_sound_for(&[event(Event::Regressed, BuildResult::Failed)]),
        Some("/sounds/Failed.wav")
    );
    assert_eq!(
        c.custom_sound_for(&[event(Event::Regressed, BuildResult::Unknown)]),
        None
    );
}

#[test]
fn invalid_stored_paths_fail_without_rewriting_the_settings() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let mut store = ConfigStore::open(&file).unwrap();
    store
        .update(|c| c.set_custom_sound(Failed, "/local/fail.wav"))
        .unwrap();
    let mut saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    for path in [
        "relative.wav",
        "C:relative.wav",
        "1:/file.wav",
        "/extensionless",
        r"\serverile.wav",
        "//server/file.wav",
        "/file.mp3",
        "/bad
file.wav",
        "",
    ] {
        saved["custom_sounds"]["failed"] = path.into();
        let bytes = serde_json::to_vec(&saved).unwrap();
        std::fs::write(&file, &bytes).unwrap();
        assert_eq!(
            ConfigStore::open(&file).err(),
            Some(ConfigError::InvalidSoundPath)
        );
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
    }
}
