use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore, Configuration},
    desktop::settings::ControllerSettings,
};
use std::fs;

#[test]
fn defaults_restart_strict_values_and_legacy_replacement_preserve_theme() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    for bytes in [
        r#"{"version":1,"servers":[]}"#,
        r#"{"version":2,"servers":[],"notifications":{"enabled":true,"muted":[]}}"#,
    ] {
        fs::write(&path, bytes).unwrap();
        let mut settings = ControllerSettings::open(&path).unwrap();
        assert!(!settings.configuration().dark_theme());
        assert!(!settings.set_dark_theme(false).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
        for dark in [true, false, true] {
            assert!(settings.set_dark_theme(dark).unwrap());
            assert_eq!(
                ConfigStore::open(&path).unwrap().config().dark_theme(),
                dark
            );
        }
        let mut candidate = settings.configuration().clone();
        candidate
            .merge_import(&Configuration::default(), true)
            .unwrap();
        assert!(candidate.dark_theme());
    }
    for value in [
        "null",
        "0",
        "\"true\"",
        "[]",
        "{}",
        "true,\"dark_theme\":false",
    ] {
        let bytes = format!(
            r#"{{"version":2,"servers":[],"notifications":{{"enabled":true,"muted":[]}},"dark_theme":{value}}}"#
        );
        fs::write(&path, &bytes).unwrap();
        assert!(matches!(
            ConfigStore::open(&path),
            Err(ConfigError::InvalidDocument)
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), bytes);
    }
}
