use super::*;
use rusty_jenkins_tray::{
    credentials::{CredentialVault, Credentials},
    desktop::settings::ControllerSettings,
    legacy_import::SourceFormat,
};
fn wait(h: &mut Harness<Desktop>) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while h.state().settings.as_ref().unwrap().import.busy() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 0);
        h.run();
        std::thread::yield_now();
    }
    h.state_mut().tick(&egui::Context::default(), 0);
    h.run();
}
#[test]
fn properties_format_is_explicit_preview_is_invalidated_and_confirmed_import_keeps_existing_secrets()
 {
    for dark in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("jenkins.properties");
        let target = root.path().join("settings.json");
        let original=b"servers.count=1\nservers[0].url=https://legacy.example/jenkins/\nservers[0].displayName=Old\nservers[0].displayName=Legacy CI\nservers[0].username=private-user\nservers[0].passwordBase64=cHJpdmF0ZS1zZWNyZXQ=\nprojects.count=1\nprojects[0].server=0\nprojects[0].name=api\nprojects[0].url=https://legacy.example/jenkins/job/api/\ngeneral.RefreshTimeInSeconds=27\nprivate.key=private-value\n";
        std::fs::write(&src, original).unwrap();
        let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
        if dark {
            vault
                .save(
                    "https://legacy.example/jenkins/",
                    &Credentials::new("existing-user", "existing-secret").unwrap(),
                )
                .unwrap();
        }
        let mut settings = ControllerSettings::open(&target).unwrap();
        settings.import.path = src.to_string_lossy().into_owned();
        settings.import.attach(vault.clone());
        let (mut desktop, monitor, _) = setup(Configuration::default());
        desktop.dark = dark;
        desktop.settings = Some(settings);
        desktop.settings_open = true;
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
        h.get_by_label("Import original settings…").click();
        h.run();
        assert!(
            h.query_by_label("Original JSON").is_some(),
            "the source format choice is missing"
        );
        assert!(h.query_by_label("Legacy properties").is_some());
        assert_eq!(
            h.state().settings.as_ref().unwrap().import.source_format,
            SourceFormat::Json
        );
        h.get_by_label("Legacy properties").focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();
        h.get_by_label("Inspect file").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        wait(&mut h);
        assert!(h.query_by_label("Legacy CI").is_some());
        assert!(
            h.query_by_label("Refresh interval: 27 seconds").is_some(),
            "source preference values are missing"
        );
        assert!(h.query_by_label("Automatic update checks: On").is_some());
        assert!(h.query_by_label("Project display names: Off").is_some());
        assert!(h.query_by_label("Status window icon: On").is_some());
        assert!(
            h.query_by_label("Treat unstable builds as failed: On")
                .is_some()
        );
        assert!(
            h.query_by_label("Desktop alerts: Off · Sound: Off")
                .is_some()
        );
        assert!(
            h.query_by_label_contains("Repeated legacy properties: 1")
                .is_some()
        );
        assert!(
            h.query_by_label_contains("Unrecognized legacy properties: 1")
                .is_some()
        );
        for text in [
            "private-user",
            "private-secret",
            "private.key",
            "private-value",
        ] {
            assert!(h.query_by_label_contains(text).is_none());
        }
        assert!(!target.exists());
        assert!(
            h.state()
                .settings
                .as_ref()
                .unwrap()
                .import
                .preview
                .is_some()
        );
        h.get_by_label("Original JSON").scroll_to_me();
        h.run();
        h.get_by_label("Original JSON").click();
        h.run();
        assert!(
            h.state()
                .settings
                .as_ref()
                .unwrap()
                .import
                .preview
                .is_none()
        );
        assert!(h.query_by_label("Confirm import").is_none());
        h.get_by_label("Inspect file").click();
        h.run();
        wait(&mut h);
        assert!(h.query_by_label_contains("The source is invalid").is_some());
        h.get_by_label("Legacy properties").click();
        h.run();
        h.get_by_label("Inspect file").click();
        h.run();
        wait(&mut h);
        h.get_by_label("Replace the preferences shown above")
            .scroll_to_me();
        h.run();
        h.get_by_label("Replace the preferences shown above")
            .click();
        h.run();
        h.get_by_label("Confirm import").scroll_to_me();
        h.run();
        let rect = h.get_by_label("Confirm import").rect();
        assert!(rect.top() >= 0.0 && rect.bottom() <= 420.0);
        h.get_by_label("Confirm import").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        wait(&mut h);
        assert!(h.query_by_label("Import completed.").is_some());
        assert_eq!(h.state().configuration.refresh_interval_seconds(), 27);
        assert!(
            h.state()
                .configuration
                .notifications()
                .treat_unstable_as_failed
        );
        assert_eq!(monitor.borrow().refreshes, 1);
        assert_eq!(
            vault
                .load("https://legacy.example/jenkins/")
                .unwrap()
                .unwrap()
                .token(),
            if dark {
                "existing-secret"
            } else {
                "private-secret"
            }
        );
        assert_eq!(std::fs::read(&src).unwrap(), original);
        let saved = std::fs::read_to_string(&target).unwrap();
        for text in [
            "private-user",
            "private-secret",
            "private.key",
            "private-value",
        ] {
            assert!(!saved.contains(text));
        }
        assert_eq!(
            rusty_jenkins_tray::config::ConfigStore::open(&target)
                .unwrap()
                .config(),
            &h.state().configuration
        );
    }
}
