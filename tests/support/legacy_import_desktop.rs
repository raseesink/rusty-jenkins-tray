use super::*;
use rusty_jenkins_tray::{credentials::CredentialVault, desktop::settings::ControllerSettings};
use serde_json::json;
fn source(path: &Path, failed_sound: &str) {
    std::fs::write(path,serde_json::to_vec(&json!({"servers":[{"url":"https://migration.example/","displayName":"Migrated",
        "credentials":["private-user","cHJpdmF0ZS1wYXNz"],"ignoreUntrustedCertificate":true,"projects":[{"name":"api","displayName":null,"url":"https://migration.example/job/api/","acknowledged":true,"token":"private-build-token","causetext":"private-cause"}]}],
        "notificationSettings":{"soundNotifications":true,"balloonNotifications":false,"failedSoundPath":failed_sound,"fixedSoundPath":"private-sound.wav","treatUnstableAsFailed":true},
        "generalSettings":{"refreshIntervalInSeconds":45,"checkForUpdates":false,"updateMainWindowIcon":true,"showProjectDisplayNameInMainUI":true,"integrateWithClaimPlugin":true}})).unwrap()).unwrap();
}
fn wait(h: &mut Harness<Desktop>) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while h.state().settings.as_ref().unwrap().import.busy() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 0);
        h.run();
        std::thread::sleep(Duration::from_millis(2));
    }
    h.state_mut().tick(&egui::Context::default(), 0);
    h.run();
}
#[test]
fn keyboard_import_preview_and_confirmation_work_at_minimum_size_in_both_themes() {
    for dark in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let source_path = root.path().join("jenkins.configuration");
        source(&source_path, "/private-saved.wav");
        let original = std::fs::read(&source_path).unwrap();
        let settings_path = root.path().join("settings.json");
        let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
        let (mut desktop, monitor, _) = setup(Configuration::default());
        desktop.dark = dark;
        let mut settings = ControllerSettings::open(&settings_path).unwrap();
        settings.import.attach(vault.clone());
        settings.import.path = source_path.to_string_lossy().into_owned();
        desktop.settings = Some(settings);
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
        h.get_by_label("Settings").click();
        h.run();
        h.get_by_label("Notifications").click_accesskit();
        h.run();
        h.get_by_label("Custom build sounds").click_accesskit();
        h.run();
        h.get_by_label("Custom WAV file").focus();
        h.run();
        h.input_mut()
            .events
            .push(egui::Event::Text("/old-draft.wav".into()));
        h.run();
        assert_eq!(
            h.get_by_label("Custom WAV file")
                .accesskit_node()
                .value()
                .as_deref(),
            Some("/old-draft.wav")
        );
        h.get_by_label("Import original settings…").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert!(h.query_by_label("Notifications").is_none());
        assert!(h.query_by_label("General").is_none());
        h.get_by_label("Inspect file").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        wait(&mut h);
        assert!(!settings_path.exists());
        assert!(vault.load("https://migration.example/").unwrap().is_none());
        assert!(
            h.query_by_label_contains("1 controller credentials")
                .is_some()
        );
        assert!(
            h.query_by_label("Desktop alert service unavailable.")
                .is_none()
        );
        assert!(
            h.query_by_label("Login launch management unavailable.")
                .is_none()
        );
        for notice in [
            "Certificate bypass",
            "Invalid custom WAV paths",
            "Custom WAV choices: 1",
            "Treat unstable builds as failed: On",
            "Status window icon: On",
            "Saved acknowledgements",
        ] {
            assert!(h.query_by_label_contains(notice).is_some(), "{notice}");
        }
        for secret in [
            "private-user",
            "private-pass",
            "private-build-token",
            "private-cause",
            "private-sound.wav",
            "private-saved.wav",
        ] {
            assert!(h.query_by_label_contains(secret).is_none());
        }
        h.get_by_label("Replace the preferences shown above")
            .scroll_to_me();
        h.run();
        h.get_by_label("Replace the preferences shown above")
            .focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();
        h.get_by_label("Confirm import").scroll_to_me();
        h.run();
        let rect = h.get_by_label("Confirm import").rect();
        assert!(rect.top() >= 0.0 && rect.bottom() <= 420.0);
        h.get_by_label("Confirm import").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(
            h.state_mut()
                .settings
                .as_mut()
                .unwrap()
                .set_automatic_update_checks(false),
            Err(rusty_jenkins_tray::config::ConfigError::Busy)
        );
        let s = h.state_mut().settings.as_mut().unwrap();
        s.name = "Suspended".into();
        s.url = "https://suspended.example/".into();
        assert_eq!(
            s.save(),
            Err(
                rusty_jenkins_tray::desktop::settings::SettingsError::Configuration(
                    rusty_jenkins_tray::config::ConfigError::Busy
                )
            )
        );
        wait(&mut h);
        assert!(h.query_by_label("Import completed.").is_some());
        assert_eq!(h.state().configuration.refresh_interval_seconds(), 45);
        assert!(!h.state().configuration.automatic_update_checks());
        assert!(h.state().configuration.status_window_icon());
        assert!(
            h.state()
                .configuration
                .notifications()
                .treat_unstable_as_failed
        );
        assert_eq!(monitor.borrow().refreshes, 1);
        assert_eq!(h.state().configuration.servers().len(), 1);
        assert_eq!(
            vault
                .load("https://migration.example/")
                .unwrap()
                .unwrap()
                .token(),
            "private-pass"
        );
        assert_eq!(std::fs::read(&source_path).unwrap(), original);
        h.get_by_label("Cancel import").scroll_to_me();
        h.run();
        h.get_by_label("Cancel import").click();
        h.run();
        assert_eq!(
            h.get_by_label("Notifications")
                .accesskit_node()
                .data()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        if h.query_by_label("Custom WAV file").is_none() {
            h.get_by_label("Custom build sounds").click_accesskit();
            h.run();
        }
        assert_eq!(
            h.get_by_label("Custom WAV file")
                .accesskit_node()
                .value()
                .as_deref(),
            Some("/private-saved.wav")
        );
        h.get_by_label("Back to monitor").click();
        h.run();
        assert!(h.query_by_label("Search jobs").is_some());
    }
}
#[test]
fn cancel_hide_navigation_decline_secrets_and_source_errors_have_no_unconfirmed_effects() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("legacy");
    source(&src, "relative.wav");
    let target = root.path().join("settings.json");
    let (mut desktop, _, _) = setup(Configuration::default());
    let mut settings = ControllerSettings::open(&target).unwrap();
    settings.import.path = src.to_string_lossy().into_owned();
    desktop.settings = Some(settings);
    desktop.settings_open = true;
    let mut h = Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    h.get_by_label("Import original settings…").click();
    h.run();
    h.get_by_label("Inspect file").click();
    h.run();
    wait(&mut h);
    h.get_by_label("Back to monitor").click();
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
    assert!(!target.exists());
    h.state_mut().settings_open = true;
    h.run();
    h.get_by_label("Import original settings…").click();
    h.run();
    h.get_by_label("Inspect file").click();
    h.run();
    wait(&mut h);
    h.state_mut()
        .action(Action::Hide, &egui::Context::default());
    assert!(
        h.state()
            .settings
            .as_ref()
            .unwrap()
            .import
            .preview
            .is_none()
    );
    h.state_mut()
        .action(Action::Open, &egui::Context::default());
    h.run();
    h.get_by_label("Import original settings…").click();
    h.run();
    h.state_mut().settings.as_mut().unwrap().import.path =
        root.path().join("missing").to_string_lossy().into_owned();
    h.get_by_label("Inspect file").click();
    h.run();
    wait(&mut h);
    assert!(
        h.query_by_label_contains("Unable to read a regular source")
            .is_some()
    );
    h.state_mut().settings.as_mut().unwrap().import.path = src.to_string_lossy().into_owned();
    h.get_by_label("Inspect file").click();
    h.run();
    wait(&mut h);
    h.get_by_label("Import credentials and project build tokens")
        .scroll_to_me();
    h.run();
    h.get_by_label("Import credentials and project build tokens")
        .click();
    h.run();
    h.get_by_label("Confirm import").scroll_to_me();
    h.run();
    h.get_by_label("Confirm import").click();
    h.run();
    wait(&mut h);
    assert!(
        h.query_by_label("New secrets stored: 0 · Existing entries kept: 0")
            .is_some()
    );
    assert_eq!(h.state().configuration.refresh_interval_seconds(), 15);
}

#[test]
fn editing_source_path_invalidates_the_old_confirmation_candidate() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("source");
    source(&src, "relative.wav");
    let (mut desktop, _, _) = setup(Configuration::default());
    let mut s = ControllerSettings::open(&root.path().join("settings.json")).unwrap();
    s.import.path = src.to_string_lossy().into_owned();
    s.inspect_import();
    desktop.settings = Some(s);
    desktop.settings_open = true;
    let mut h = Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    wait(&mut h);
    assert!(
        h.query_by_label_contains("Sound-only delivery has no saved WAV choice")
            .is_some()
    );
    assert!(h.query_by_label("Confirm import").is_some());
    h.get_by_label("Source file path").focus();
    h.run();
    h.get_by_label("Source file path").type_text("-changed");
    h.run();
    assert!(
        h.query_by_label("Confirm import").is_none(),
        "editing source must discard the old candidate"
    );
    assert!(
        h.state()
            .settings
            .as_ref()
            .unwrap()
            .import
            .preview
            .is_none()
    );
}
