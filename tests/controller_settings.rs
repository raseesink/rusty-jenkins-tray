use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore},
    desktop::settings::{ControllerSettings, SettingsError, configuration_path},
};
use std::path::Path;

#[test]
fn ca_certificate_widgets_review_save_replace_and_remove_explicitly() {
    for theme in [eframe::egui::Theme::Light, eframe::egui::Theme::Dark] {
        exercise_ca_certificate_widgets(theme);
    }
}

fn exercise_ca_certificate_widgets(theme: eframe::egui::Theme) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let address = "https://ci.example/team/";
    let mut editor = ControllerSettings::open(&path).unwrap();
    let mut harness = Harness::builder()
        .with_size([640.0, 420.0])
        .with_theme(theme)
        .build_ui_state(
            |ui, state: &mut ControllerSettings| {
                state.show(ui);
            },
            {
                editor.name = "CI".into();
                editor.url = address.into();
                editor.save().unwrap();
                editor
            },
        );
    let activate = |harness: &mut Harness<'_, ControllerSettings>, label: &str| {
        harness.get_by_label(label).click_accesskit();
        harness.run();
    };
    let make_ca = || {
        let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        params
            .self_signed(&rcgen::KeyPair::generate().unwrap())
            .unwrap()
            .pem()
    };
    let first = make_ca();
    let second = make_ca();
    let paste = |harness: &mut Harness<'_, ControllerSettings>, input: &str| {
        harness.get_by_label("Public CA certificate (PEM)").focus();
        harness.run();
        harness.event(eframe::egui::Event::Paste(input.into()));
        harness.run();
    };
    activate(&mut harness, "Add CA certificate");
    paste(&mut harness, &first.repeat(100));
    let review = harness.get_by_label("Review certificate");
    assert!(review.rect().bottom() < 420.0);
    review.focus();
    harness.run();
    harness.key_press(eframe::egui::Key::Enter);
    harness.run();
    assert_eq!(
        harness.state().error,
        Some(SettingsError::Configuration(
            ConfigError::InvalidCertificate
        ))
    );
    activate(&mut harness, "Cancel certificate edit");
    assert_eq!(harness.state().error, None);
    activate(&mut harness, "Add CA certificate");
    harness.key_press(eframe::egui::Key::Escape);
    harness.run();
    assert!(harness.query_by_label("Review certificate").is_none());
    for (button, pem) in [
        ("Add CA certificate", &first),
        ("Replace CA certificate", &second),
    ] {
        let before = ConfigStore::open(&path).unwrap().config().clone();
        activate(&mut harness, button);
        paste(&mut harness, pem);
        activate(&mut harness, "Review certificate");
        let expected = rusty_jenkins_tray::config::ControllerCertificate::from_pem(pem).unwrap();
        assert!(
            harness.query_by_label("Save CA certificate").is_some(),
            "{:?}",
            harness.state().error
        );
        assert!(
            harness.query_by_label(&expected.fingerprint()).is_some()
                || harness.query_by_value(&expected.fingerprint()).is_some()
        );
        assert_eq!(ConfigStore::open(&path).unwrap().config(), &before);
        activate(&mut harness, "Save CA certificate");
        assert_eq!(
            ConfigStore::open(&path)
                .unwrap()
                .config()
                .controller_certificate(address),
            Some(&expected)
        );
    }
    activate(&mut harness, "Remove CA certificate");
    let saved = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    activate(&mut harness, "Confirm CA removal");
    assert_eq!(
        harness.state().error,
        Some(SettingsError::Configuration(ConfigError::Storage))
    );
    assert!(
        harness
            .state()
            .configuration()
            .controller_certificate(address)
            .is_some()
    );
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, saved).unwrap();
    activate(&mut harness, "Confirm CA removal");
    assert_eq!(
        ConfigStore::open(&path)
            .unwrap()
            .config()
            .controller_certificate(address),
        None
    );
}

#[test]
fn default_path_and_explicit_override_are_independent() {
    assert_eq!(
        configuration_path(None, Some(Path::new("os-config"))).unwrap(),
        Path::new("os-config/RustyJenkinsTray/settings.json")
    );
    assert_eq!(
        configuration_path(Some(Path::new("custom.json")), None).unwrap(),
        Path::new("custom.json")
    );
    assert_eq!(configuration_path(None, None), Err(SettingsError::Location));
}

#[test]
fn drafts_save_restart_edit_cancel_and_confirm_removal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut editor = ControllerSettings::open(&path).unwrap();
    assert!(!path.exists());
    editor.name = "  Production  ".into();
    editor.url = "https://ci.example".into();
    assert!(editor.save().unwrap());
    let saved = editor.configuration().clone();
    assert_eq!(
        saved.servers()["https://ci.example/"].display_name,
        "Production"
    );
    assert_eq!(ConfigStore::open(&path).unwrap().config(), &saved);
    editor.name = "discard me".into();
    editor.cancel();
    assert_eq!(editor.name, "Production");
    editor.url = "https://new.example/jenkins/".into();
    editor.name = "Renamed".into();
    editor.save().unwrap();
    assert!(
        !editor
            .configuration()
            .servers()
            .contains_key("https://ci.example/")
    );
    editor.request_remove();
    editor.cancel_remove();
    assert!(!editor.confirm_remove().unwrap());
    assert_eq!(editor.configuration().servers().len(), 1);
    editor.request_remove();
    assert!(editor.confirm_remove().unwrap());
    assert!(editor.configuration().servers().is_empty());
    assert!(
        ConfigStore::open(&path)
            .unwrap()
            .config()
            .servers()
            .is_empty()
    );
    assert_eq!(editor.name, "");
    editor.new_server();
    editor.cancel();
    editor.request_remove();
    assert!(!editor.confirm_remove().unwrap());
    assert!(!editor.select("https://absent.example/"));
}

#[test]
fn validation_and_real_storage_failures_preserve_committed_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut editor = ControllerSettings::open(&path).unwrap();
    editor.url = "https://ci.example/".into();
    assert_eq!(editor.save(), Err(SettingsError::Name));
    editor.name = "CI".into();
    editor.url = "https://username:secret@ci.example/".into();
    assert_eq!(
        editor.save(),
        Err(SettingsError::Configuration(ConfigError::InvalidUrl))
    );
    editor.url = "https://ci.example/".into();
    editor.save().unwrap();
    let saved = editor.configuration().clone();
    let bytes = std::fs::read(&path).unwrap();
    editor.new_server();
    editor.name = "Duplicate".into();
    editor.url = "https://ci.example".into();
    assert_eq!(
        editor.save(),
        Err(SettingsError::Configuration(ConfigError::DuplicateServer))
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    editor.select("https://ci.example/");
    editor.name = "Changed".into();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert_eq!(
        editor.save(),
        Err(SettingsError::Configuration(ConfigError::Storage))
    );
    editor.request_remove();
    assert_eq!(
        editor.confirm_remove(),
        Err(SettingsError::Configuration(ConfigError::Storage))
    );
    assert_eq!(editor.configuration(), &saved);
    assert_eq!(editor.name, "Changed");
    assert!(ControllerSettings::open(&path).is_err());
    for error in [
        SettingsError::Name,
        SettingsError::AuthenticationBusy,
        SettingsError::Location,
        SettingsError::Configuration(ConfigError::InvalidUrl),
        SettingsError::Configuration(ConfigError::DuplicateServer),
        SettingsError::Configuration(ConfigError::UnknownServer),
        SettingsError::Configuration(ConfigError::Storage),
    ] {
        assert!(!error.to_string().contains("secret"));
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn real_widgets_manage_persisted_servers_and_report_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let editor = ControllerSettings::open(&path).unwrap();
    let mut harness = Harness::new_ui_state(
        |ui, state: &mut ControllerSettings| {
            state.show(ui);
        },
        editor,
    );
    assert!(harness.query_by_label("No servers configured.").is_some());
    harness.get_by_label("Save server").click();
    harness.run();
    assert!(harness.query_by_label("Enter a server name.").is_some());
    harness.get_by_label("Server name").click();
    harness.get_by_label("Server name").type_text("Production");
    harness.get_by_label("Server URL").click();
    harness
        .get_by_label("Server URL")
        .type_text("https://ci.example/");
    harness.run();
    harness.get_by_label("Save server").click();
    harness.run();
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().servers().len(),
        1
    );
    harness.get_by_label("New server").click();
    harness.run();
    harness.get_by_label("Production").click();
    harness.run();
    harness.get_by_label("Cancel edit").click();
    harness.run();
    harness.get_by_label("Remove server").click();
    harness.run();
    harness.get_by_label("Keep server").click();
    harness.run();
    harness.get_by_label("Remove server").click();
    harness.run();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    harness.get_by_label("Confirm removal").click();
    harness.run();
    assert!(
        harness
            .query_by_label("Unable to save settings. Check the settings file and try again.")
            .is_some()
    );
    assert_eq!(harness.state().configuration().servers().len(), 1);
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, bytes).unwrap();
    harness.get_by_label("Confirm removal").click();
    harness.run();
    assert!(harness.state().configuration().servers().is_empty());
}

#[test]
fn relocation_preserves_relative_project_selection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|configuration| {
            configuration.add_server("https://ci.example/", "CI")?;
            configuration.set_selected(
                "https://ci.example/",
                &[rusty_jenkins_tray::jenkins::DiscoveredJob {
                    path: vec!["Folder".into(), "API".into()],
                    job: rusty_jenkins_tray::jenkins::JobEntry {
                        name: "API".into(),
                        url: "https://ci.example/job/api/".into(),
                        class: None,
                        color: None,
                    },
                }],
                true,
            )
        })
        .unwrap();
    let mut editor = ControllerSettings::open(&path).unwrap();
    assert!(editor.select("https://ci.example/"));
    editor.url = "https://new.example/".into();
    editor.save().unwrap();
    assert_eq!(
        editor.configuration().servers()["https://new.example/"].selected["job/api/"],
        vec!["Folder", "API"]
    );
}

#[test]
fn forget_uses_the_saved_address_even_when_the_url_draft_changes() {
    use rusty_jenkins_tray::{
        credentials::{CredentialVault, Credentials},
        desktop::authentication::CredentialWorker,
    };
    use std::time::{Duration, Instant};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut editor = ControllerSettings::open(&path).unwrap();
    editor.name = "CI".into();
    editor.url = "https://ci.example/".into();
    editor.save().unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    for url in ["https://ci.example/", "https://other.example/"] {
        vault
            .save(url, &Credentials::new("user", "token").unwrap())
            .unwrap();
    }
    editor
        .authentication
        .attach(CredentialWorker::spawn(Box::new(vault.clone())));
    editor.url = "https://other.example/".into();
    editor.authentication.request_forget();
    editor.authentication.confirm_forget().unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while editor.authentication.busy() {
        editor.authentication.poll();
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert!(vault.load("https://ci.example/").unwrap().is_none());
    assert!(vault.load("https://other.example/").unwrap().is_some());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}
