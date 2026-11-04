#![cfg(any(target_os = "macos", target_os = "windows"))]

use rusty_jenkins_tray::credentials::{CredentialVault, Credentials};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn native_provider_can_be_constructed_without_global_defaults() {
    assert!(CredentialVault::native().is_ok());
}

#[test]
#[ignore = "explicit native secure-store smoke test; creates and deletes only a generated test entry"]
fn disposable_native_credentials_survive_a_fresh_provider_and_are_deleted() {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let url = format!(
        "https://native-smoke-{}-{id}.invalid/jenkins/",
        std::process::id()
    );
    let vault = CredentialVault::native().unwrap();
    struct Cleanup<'a>(&'a CredentialVault, &'a str);
    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            let _ = self.0.delete(self.1);
        }
    }
    let _cleanup = Cleanup(&vault, &url);
    assert!(vault.load(&url).unwrap().is_none());
    vault
        .save(
            &url,
            &Credentials::new("native-test-user", "native-test-token").unwrap(),
        )
        .unwrap();
    let fresh = CredentialVault::native().unwrap();
    let pair = fresh.load(&url).unwrap().unwrap();
    assert_eq!(
        (pair.username(), pair.token()),
        ("native-test-user", "native-test-token")
    );
    fresh
        .save(
            &url,
            &Credentials::new("replacement", "replacement-token").unwrap(),
        )
        .unwrap();
    assert_eq!(vault.load(&url).unwrap().unwrap().username(), "replacement");
    fresh.delete(&url).unwrap();
    assert!(vault.load(&url).unwrap().is_none());
    vault.delete(&url).unwrap();
}
