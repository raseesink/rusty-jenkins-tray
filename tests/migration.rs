use rusty_jenkins_tray::{
    config::{ConfigStore, Configuration},
    credentials::{BuildOptions, CredentialVault, Credentials},
    legacy_import,
};
use serde_json::json;

fn candidate() -> legacy_import::ImportCandidate {
    legacy_import::decode(&serde_json::to_vec(&json!({"servers":[{"url":"https://import.example/jenkins/","displayName":"Imported",
        "credentials":["migration-user","c2VjcmV0"],"projects":[{"name":"api","url":"https://import.example/jenkins/job/api/","token":"job-secret","causetext":"migration"}]}],
        "generalSettings":{"refreshIntervalInSeconds":42,"checkForUpdates":false},
        "notificationSettings":{"balloonNotifications":true,"soundNotifications":true}})).unwrap()).unwrap()
}
#[test]
fn conditional_vault_insert_keeps_existing_controller_and_job_payloads() {
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let controller = "https://import.example/jenkins/";
    let original = Credentials::new("old-user", "old-secret").unwrap();
    let replacement = Credentials::new("new-user", "new-secret").unwrap();
    assert!(vault.save_if_absent(controller, &original).unwrap());
    assert!(!vault.save_if_absent(controller, &replacement).unwrap());
    assert_eq!(
        vault.load(controller).unwrap().unwrap().token(),
        "old-secret"
    );
    let identity =
        rusty_jenkins_tray::credentials::build_options_identity(controller, "job/api/").unwrap();
    assert!(
        vault
            .save_build_options_if_absent(&identity, &BuildOptions::new("old", "cause").unwrap())
            .unwrap()
    );
    assert!(
        !vault
            .save_build_options_if_absent(&identity, &BuildOptions::new("new", "cause").unwrap())
            .unwrap()
    );
    assert_eq!(
        vault
            .load_build_options(&identity)
            .unwrap()
            .unwrap()
            .token(),
        "old"
    );
}

#[test]
fn additive_migration_preserves_existing_choices_and_separates_secrets_from_json() {
    use rusty_jenkins_tray::migration::{Choices, commit};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            c.add_server("https://existing.example/", "Existing")?;
            c.set_refresh_interval_seconds(17)?;
            Ok(())
        })
        .unwrap();
    let expected = store.config().clone();
    let mut vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let done = commit(
        &path,
        &expected,
        candidate(),
        Choices::default(),
        &mut vault,
    )
    .unwrap();
    assert_eq!(done.store.config().servers().len(), 2);
    assert_eq!(done.store.config().refresh_interval_seconds(), 17);
    assert_eq!(
        done.store.config().notifications(),
        expected.notifications()
    );
    assert_eq!(done.receipt.stored, 2);
    assert_eq!(done.receipt.kept, 0);
    assert_eq!(
        vault
            .load("https://import.example/jenkins/")
            .unwrap()
            .unwrap()
            .token(),
        "secret"
    );
    assert_eq!(
        ConfigStore::open(&path).unwrap().config(),
        done.store.config()
    );
    let bytes = std::fs::read_to_string(&path).unwrap();
    for private in ["migration-user", "secret", "migration"] {
        assert!(!bytes.contains(private));
    }
    let before = std::fs::read(&path).unwrap();
    let error = commit(
        &path,
        done.store.config(),
        candidate(),
        Choices::default(),
        &mut vault,
    )
    .err()
    .unwrap();
    assert_eq!(error.error, rusty_jenkins_tray::migration::Error::Conflict);
    assert_eq!(error.receipt.stored, 0);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[derive(Default)]
struct Vault {
    calls: usize,
    fail: Option<usize>,
    keep: bool,
    after: Option<Box<dyn FnMut() + Send>>,
}
impl Vault {
    fn write(&mut self) -> Result<bool, rusty_jenkins_tray::credentials::CredentialError> {
        self.calls += 1;
        if let Some(after) = &mut self.after {
            after();
        }
        if self.fail == Some(self.calls) {
            Err(rusty_jenkins_tray::credentials::CredentialError::Unavailable)
        } else {
            Ok(!self.keep)
        }
    }
}
impl rusty_jenkins_tray::migration::ImportVault for Vault {
    fn credentials(
        &mut self,
        _: &str,
        _: &Credentials,
    ) -> Result<bool, rusty_jenkins_tray::credentials::CredentialError> {
        self.write()
    }
    fn options(
        &mut self,
        _: &str,
        _: &BuildOptions,
    ) -> Result<bool, rusty_jenkins_tray::credentials::CredentialError> {
        self.write()
    }
}
#[test]
fn explicit_choices_conflicts_and_partial_effects_follow_transaction_contract() {
    use rusty_jenkins_tray::migration::{Choices, Error, commit};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let expected = Configuration::default();
    let mut vault = Vault::default();
    let done = commit(
        &path,
        &expected,
        candidate(),
        Choices {
            secrets: false,
            preferences: true,
        },
        &mut vault,
    )
    .unwrap();
    assert_eq!(vault.calls, 0);
    assert_eq!(done.store.config().refresh_interval_seconds(), 42);
    assert!(!done.store.config().automatic_update_checks());
    assert!(done.store.config().delivery().enabled);
    let failed = commit(
        &path,
        &expected,
        candidate(),
        Choices::default(),
        &mut vault,
    )
    .err()
    .unwrap();
    assert_eq!(failed.error, Error::Changed);
    assert_eq!(vault.calls, 0);
    let before = std::fs::read(&path).unwrap();
    let failed = commit(
        &path,
        done.store.config(),
        candidate(),
        Choices::default(),
        &mut vault,
    )
    .err()
    .unwrap();
    assert_eq!(failed.error, Error::Conflict);
    assert_eq!(vault.calls, 0);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let fresh = root.path().join("fresh.json");
    for fail in [1, 2] {
        let mut vault = Vault {
            fail: Some(fail),
            ..Default::default()
        };
        let failed = commit(
            &fresh,
            &expected,
            candidate(),
            Choices::default(),
            &mut vault,
        )
        .err()
        .unwrap();
        assert_eq!(failed.error, Error::Vault);
        assert_eq!(failed.receipt.stored, fail - 1);
        assert!(!fresh.exists());
    }
    let mut vault = Vault {
        keep: true,
        ..Default::default()
    };
    let done = commit(
        &fresh,
        &expected,
        candidate(),
        Choices::default(),
        &mut vault,
    )
    .unwrap();
    assert_eq!(done.receipt.kept, 2);
    assert_eq!(done.receipt.stored, 0);
    let missing = root.path().join("changed.json");
    let change_path = missing.clone();
    let mut vault = Vault {
        after: Some(Box::new(move || {
            ConfigStore::open(&change_path)
                .unwrap()
                .update(|c| {
                    if c.servers().is_empty() {
                        c.add_server("https://external.example/", "External")?;
                    }
                    Ok(())
                })
                .unwrap();
        })),
        ..Default::default()
    };
    let failed = commit(
        &missing,
        &expected,
        candidate(),
        Choices::default(),
        &mut vault,
    )
    .err()
    .unwrap();
    assert_eq!(failed.error, Error::Changed);
    assert_eq!(failed.receipt.stored, 2);
    assert_eq!(
        ConfigStore::open(&missing)
            .unwrap()
            .config()
            .servers()
            .len(),
        1
    );
    for error in [
        Error::Source,
        Error::Decode(legacy_import::ImportError::TooLarge),
        Error::Conflict,
        Error::Changed,
        Error::Settings,
        Error::Vault,
        Error::InvalidCandidate,
        Error::Worker,
    ] {
        assert!(!error.to_string().is_empty());
        assert!(!format!("{error:?}").contains("secret"));
    }
}

#[test]
fn bounded_source_inspection_preserves_original_file_and_rejects_nonregular_sources() {
    use rusty_jenkins_tray::migration::{Error, read_source};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("jenkins.configuration");
    let source = br#"{"servers":[]}"#;
    std::fs::write(&path, source).unwrap();
    assert!(
        read_source(&path)
            .unwrap()
            .configuration
            .servers()
            .is_empty()
    );
    assert_eq!(std::fs::read(&path).unwrap(), source);
    assert_eq!(read_source(root.path()).unwrap_err(), Error::Source);
    assert_eq!(
        read_source(&root.path().join("missing")).unwrap_err(),
        Error::Source
    );
    let oversized = std::fs::File::create(&path).unwrap();
    oversized
        .set_len((legacy_import::MAX_BYTES + 5000) as u64)
        .unwrap();
    assert_eq!(
        read_source(&path).unwrap_err(),
        Error::Decode(legacy_import::ImportError::TooLarge)
    );
    std::fs::write(&path, b"invalid private").unwrap();
    assert!(matches!(read_source(&path), Err(Error::Decode(_))));
}

#[test]
fn forged_secret_identities_and_unrepresentable_selection_never_reach_the_vault() {
    use rusty_jenkins_tray::migration::{Choices, Error, commit};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let expected = Configuration::default();
    let mut vault = Vault::default();
    let mut source = candidate();
    source.credentials.insert(
        "https://unrelated.example/".into(),
        Credentials::new("user", "secret").unwrap(),
    );
    assert_eq!(
        commit(&path, &expected, source, Choices::default(), &mut vault)
            .err()
            .unwrap()
            .error,
        Error::InvalidCandidate
    );
    for (controller, relative) in [
        ("https://unrelated.example/", "job/x/"),
        ("https://import.example/jenkins/", "job/unselected/"),
    ] {
        let mut source = candidate();
        source.build_options.insert(
            rusty_jenkins_tray::polling::JobKey {
                controller: controller.into(),
                relative_url: relative.into(),
            },
            BuildOptions::new("secret", "").unwrap(),
        );
        assert_eq!(
            commit(&path, &expected, source, Choices::default(), &mut vault)
                .err()
                .unwrap()
                .error,
            Error::InvalidCandidate
        );
    }
    let mut source = candidate();
    source
        .configuration
        .set_selected(
            "https://import.example/jenkins/",
            &[rusty_jenkins_tray::jenkins::DiscoveredJob {
                path: vec!["bad".into()],
                job: rusty_jenkins_tray::jenkins::JobEntry {
                    name: "bad".into(),
                    url: "https://import.example/jenkins//job/bad/".into(),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    assert_eq!(
        commit(&path, &expected, source, Choices::default(), &mut vault)
            .err()
            .unwrap()
            .error,
        Error::InvalidCandidate
    );
    assert_eq!(vault.calls, 0);
    assert!(!path.exists());
    // The optional native backend cannot silently claim success if unattached.
    let mut absent: Option<CredentialVault> = None;
    assert_eq!(
        commit(
            &path,
            &expected,
            candidate(),
            Choices::default(),
            &mut absent
        )
        .err()
        .unwrap()
        .error,
        Error::Vault
    );
    let mut source = candidate();
    source.credentials.clear();
    assert_eq!(
        commit(&path, &expected, source, Choices::default(), &mut absent)
            .err()
            .unwrap()
            .error,
        Error::Vault
    );
    let mut attached = Some(CredentialVault::with_store(
        keyring_core::mock::Store::new().unwrap(),
    ));
    assert!(
        commit(
            &path,
            &expected,
            candidate(),
            Choices::default(),
            &mut attached
        )
        .is_ok()
    );
}

#[test]
fn conditional_vault_failures_and_opaque_existing_values_do_not_become_absence() {
    use keyring_core::{api::CredentialStoreApi, mock};
    use std::collections::HashMap;
    let store = mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store.clone());
    let pair = Credentials::new("user", "secret").unwrap();
    assert!(
        vault
            .save_if_absent("https://opaque.example/", &pair)
            .unwrap()
    );
    let entry = store
        .search(&HashMap::from([(
            "service",
            rusty_jenkins_tray::credentials::SERVICE,
        )]))
        .unwrap()
        .pop()
        .unwrap();
    entry.set_secret(b"opaque-private-payload").unwrap();
    assert!(
        !vault
            .save_if_absent("https://opaque.example/", &pair)
            .unwrap()
    );
    assert_eq!(entry.get_secret().unwrap(), b"opaque-private-payload");
    entry
        .as_any()
        .downcast_ref::<mock::Cred>()
        .unwrap()
        .set_error(keyring_core::Error::PlatformFailure(Box::new(
            std::io::Error::other("private"),
        )));
    assert_eq!(
        vault.save_if_absent("https://opaque.example/", &pair),
        Err(rusty_jenkins_tray::credentials::CredentialError::Unavailable)
    );
    assert_eq!(entry.get_secret().unwrap(), b"opaque-private-payload");
    assert!(vault.save_if_absent("invalid", &pair).is_err());
    assert!(
        vault
            .save_build_options_if_absent("invalid", &BuildOptions::new("secret", "").unwrap())
            .is_err()
    );
}

#[test]
fn invalid_option_reference_is_rejected_during_preflight_without_secret_writes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut source = candidate();
    let mut vault = Vault::default();
    let relative = "/job/bad/";
    let controller = "https://import.example/jenkins/";
    source
        .configuration
        .set_selected(
            controller,
            &[rusty_jenkins_tray::jenkins::DiscoveredJob {
                path: vec!["bad".into()],
                job: rusty_jenkins_tray::jenkins::JobEntry {
                    name: "bad".into(),
                    url: format!("{controller}{relative}"),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    source.build_options.insert(
        rusty_jenkins_tray::polling::JobKey {
            controller: controller.into(),
            relative_url: relative.into(),
        },
        BuildOptions::new("secret", "").unwrap(),
    );
    let failed = rusty_jenkins_tray::migration::commit(
        &path,
        &Configuration::default(),
        source,
        Default::default(),
        &mut vault,
    )
    .err()
    .unwrap();
    assert_eq!(
        failed.error,
        rusty_jenkins_tray::migration::Error::InvalidCandidate
    );
    assert_eq!(vault.calls, 0);
}

#[test]
fn source_open_and_atomic_settings_publication_failures_are_explicit() {
    use rusty_jenkins_tray::migration::{Choices, Error, commit, read_source};
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    std::fs::write(&source, b"private").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o0)).unwrap();
        assert_eq!(read_source(&source).unwrap_err(), Error::Source);
        std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let _guard = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&source)
            .unwrap();
        assert_eq!(read_source(&source).unwrap_err(), Error::Source);
    }
    let parent = root.path().join("target");
    std::fs::create_dir(&parent).unwrap();
    let path = parent.join("settings.json");
    ConfigStore::open(&path)
        .unwrap()
        .update(|_| Ok(()))
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    let blocked = parent.clone();
    let target = path.clone();
    let mut vault = Vault {
        after: Some(Box::new(move || {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o500)).unwrap();
            }
            #[cfg(windows)]
            {
                let mut p = std::fs::metadata(&target).unwrap().permissions();
                p.set_readonly(true);
                std::fs::set_permissions(&target, p).unwrap();
            }
            let _ = (&blocked, &target);
        })),
        ..Default::default()
    };
    let result = commit(
        &path,
        &Configuration::default(),
        candidate(),
        Choices::default(),
        &mut vault,
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    #[cfg(windows)]
    {
        let mut p = std::fs::metadata(&path).unwrap().permissions();
        // Windows read-only attribute cleanup; this block never changes Unix modes.
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&path, p).unwrap();
    }
    let error = result.err().unwrap();
    assert_eq!(error.error, Error::Settings);
    assert_eq!(error.receipt.stored, 2);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn controlled_host_gate_failure_blocks_conditional_writes_and_deletes() {
    use rusty_jenkins_tray::{credentials::CredentialError, desktop::instance::InstanceGuard};
    let root = tempfile::tempdir().unwrap();
    let gate = root.path().join("gate");
    let guard = InstanceGuard::acquire(&gate).unwrap().unwrap();
    let vault = CredentialVault::with_store_and_gate(
        keyring_core::mock::Store::new().unwrap(),
        gate.clone(),
    );
    let pair = Credentials::new("user", "secret").unwrap();
    let identity =
        rusty_jenkins_tray::credentials::build_options_identity("https://gate.example/", "job/x/")
            .unwrap();
    assert_eq!(
        vault.save_if_absent("https://gate.example/", &pair),
        Err(CredentialError::Unavailable)
    );
    assert_eq!(
        vault.delete("https://gate.example/"),
        Err(CredentialError::Unavailable)
    );
    assert_eq!(
        vault.delete_build_options(&identity),
        Err(CredentialError::Unavailable)
    );
    drop(guard);
    assert!(
        vault
            .save_if_absent("https://gate.example/", &pair)
            .unwrap()
    );
    let blocked = root.path().join("blocked");
    std::fs::write(&blocked, b"x").unwrap();
    let vault = CredentialVault::with_store_and_gate(
        keyring_core::mock::Store::new().unwrap(),
        blocked.join("gate"),
    );
    assert!(
        vault
            .save_if_absent("https://gate.example/", &pair)
            .is_err()
    );
}

#[test]
fn credential_gate_child() {
    let Some(path) = std::env::var_os("RJT_MIGRATION_TEST_GATE") else {
        return;
    };
    let vault = CredentialVault::with_store_and_gate(
        keyring_core::mock::Store::new().unwrap(),
        path.into(),
    );
    let result = vault.save_if_absent(
        "https://child-gate.example/",
        &Credentials::new("user", "secret").unwrap(),
    );
    if std::env::var_os("RJT_MIGRATION_TEST_ALLOW").is_some() {
        assert_eq!(result, Ok(true));
    } else {
        assert_eq!(
            result,
            Err(rusty_jenkins_tray::credentials::CredentialError::Unavailable)
        );
        assert!(vault.load("https://child-gate.example/").unwrap().is_none());
    }
}
#[test]
fn separate_processes_share_the_gate_and_recover_without_removing_artifacts() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("gate");
    let guard = rusty_jenkins_tray::desktop::instance::InstanceGuard::acquire(&path)
        .unwrap()
        .unwrap();
    let child = |allow: bool| {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "credential_gate_child", "--nocapture"])
            .env("RJT_MIGRATION_TEST_GATE", &path)
            .env_remove("RJT_MIGRATION_TEST_ALLOW");
        if allow {
            command.env("RJT_MIGRATION_TEST_ALLOW", "1");
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    child(false);
    drop(guard);
    child(true);
    assert!(path.with_file_name("gate.instance.lock").is_file());
}
