use keyring_core::mock;
use rusty_jenkins_tray::credentials::{
    BuildOptions, CredentialError, CredentialVault, Credentials, build_options_identity,
};
#[test]
fn options_validate_and_isolate_controller_job_case_and_controller_credentials() {
    let vault = CredentialVault::with_store(mock::Store::new().unwrap());
    let key = build_options_identity("https://CI.example/jenkins", "job/Team/job/feature%2Fmain/")
        .unwrap();
    assert_eq!(
        key,
        build_options_identity("https://ci.example/jenkins/", "job/Team/job/feature%2Fmain")
            .unwrap()
    );
    assert!(vault.load_build_options(&key).unwrap().is_none());
    let options = BuildOptions::new("secret &+=token", "Triggered by Tray ✓").unwrap();
    assert!(!format!("{options:?}").contains("secret"));
    vault
        .save(
            "https://ci.example/jenkins/",
            &Credentials::new("user", "controller-token").unwrap(),
        )
        .unwrap();
    vault.save_build_options(&key, &options).unwrap();
    let saved = vault.load_build_options(&key).unwrap().unwrap();
    assert_eq!(
        (saved.token(), saved.cause()),
        ("secret &+=token", "Triggered by Tray ✓")
    );
    for (controller, job) in [
        (
            "https://other.example/jenkins/",
            "job/Team/job/feature%2Fmain/",
        ),
        (
            "https://ci.example/Jenkins/",
            "job/Team/job/feature%2Fmain/",
        ),
        (
            "https://ci.example/jenkins/",
            "job/team/job/feature%2Fmain/",
        ),
        (
            "https://ci.example/jenkins/job/Team/",
            "job/feature%2Fmain/",
        ),
    ] {
        assert!(
            vault
                .load_build_options(&build_options_identity(controller, job).unwrap())
                .unwrap()
                .is_none()
        );
    }
    vault
        .save_build_options(&key, &BuildOptions::new("", "Cause only").unwrap())
        .unwrap();
    assert_eq!(vault.load_build_options(&key).unwrap().unwrap().token(), "");
    vault.delete_build_options(&key).unwrap();
    vault.delete_build_options(&key).unwrap();
    assert!(vault.load_build_options(&key).unwrap().is_none());
    assert_eq!(
        vault
            .load("https://ci.example/jenkins/")
            .unwrap()
            .unwrap()
            .token(),
        "controller-token"
    );
    for (token, cause) in [("", ""), (" ", "cause"), ("token", "\n"), ("\0", "cause")] {
        assert!(BuildOptions::new(token, cause).is_err());
    }
    assert!(BuildOptions::new(&"a".repeat(1024), "").is_ok());
    assert!(BuildOptions::new(&"a".repeat(1024), "a").is_err());
    assert!(build_options_identity("https://ci.example/", "../evil/").is_err());
    assert!(build_options_identity("https://user:secret@ci.example/", "job/a/").is_err());
    assert_eq!(
        vault.load_build_options("bad identity").err(),
        Some(CredentialError::InvalidUrl)
    );
}

#[test]
fn corrupt_and_unavailable_options_fail_explicitly_instead_of_becoming_absent() {
    use keyring_core::{Error, api::CredentialStoreApi};
    use rusty_jenkins_tray::credentials::BUILD_OPTIONS_SERVICE;
    use std::collections::HashMap;
    let store = mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store.clone());
    let key = build_options_identity("https://ci.example/", "job/a/").unwrap();
    let value = BuildOptions::new("token", "cause").unwrap();
    vault.save_build_options(&key, &value).unwrap();
    let entry = store
        .search(&HashMap::from([("service", BUILD_OPTIONS_SERVICE)]))
        .unwrap()
        .pop()
        .unwrap();
    for payload in [
        b"bad JSON".as_slice(),
        br#"{"version":2,"token":"token","cause":""}"#,
        br#"{"version":1,"token":"","cause":""}"#,
        br#"{"version":1,"token":"token","cause":"\n"}"#,
        br#"{"version":1,"token":"token","cause":"","extra":true}"#,
    ] {
        entry.set_secret(payload).unwrap();
        assert_eq!(
            vault.load_build_options(&key).err(),
            Some(CredentialError::Corrupt)
        );
    }
    for operation in 0..3 {
        entry
            .as_any()
            .downcast_ref::<mock::Cred>()
            .unwrap()
            .set_error(Error::PlatformFailure(Box::new(std::io::Error::other(
                "secret payload",
            ))));
        let result = match operation {
            0 => vault.load_build_options(&key).map(|_| ()),
            1 => vault.save_build_options(&key, &value),
            _ => vault.delete_build_options(&key),
        };
        assert_eq!(result, Err(CredentialError::Unavailable));
        assert!(!format!("{result:?}").contains("secret"));
    }
    for key in [
        r#"["not a URL","job/a/"]"#,
        r#"["https://ci.example/","../escape/"]"#,
    ] {
        assert_eq!(
            vault.load_build_options(key).err(),
            Some(CredentialError::InvalidUrl)
        );
    }
    vault.delete_build_options(&key).unwrap();
}

#[test]
fn distinct_saved_relative_directories_do_not_collapse_in_vault_identity() {
    assert_ne!(
        build_options_identity("https://ci.example/jenkins/", "job/a/").unwrap(),
        build_options_identity("https://ci.example/jenkins/", "job/a//").unwrap()
    );
}

#[test]
fn invalid_identity_blocks_save_and_forget_before_touching_any_entry() {
    let vault = CredentialVault::with_store(mock::Store::new().unwrap());
    let options = BuildOptions::new("token", "").unwrap();
    for identity in ["not JSON", r#"["https://ci.example/","../escape/"]"#] {
        assert_eq!(
            vault.save_build_options(identity, &options),
            Err(CredentialError::InvalidUrl)
        );
        assert_eq!(
            vault.delete_build_options(identity),
            Err(CredentialError::InvalidUrl)
        );
    }
}
