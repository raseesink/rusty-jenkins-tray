use super::*;
use keyring_core::api::{CredentialApi, CredentialStoreApi};
use std::{any::Any, collections::HashMap};
struct CheckedEntry(Entry);
fn coordinated() {
    assert!(
        matches!(
            MUTATIONS.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        ),
        "native operation must hold shared process coordination"
    );
}
impl CredentialApi for CheckedEntry {
    fn get_secret(&self) -> keyring_core::Result<Vec<u8>> {
        coordinated();
        self.0.get_secret()
    }
    fn set_secret(&self, bytes: &[u8]) -> keyring_core::Result<()> {
        coordinated();
        self.0.set_secret(bytes)
    }
    fn delete_credential(&self) -> keyring_core::Result<()> {
        coordinated();
        self.0.delete_credential()
    }
    fn get_credential(&self) -> keyring_core::Result<Option<Arc<keyring_core::api::Credential>>> {
        Ok(None)
    }
    fn get_specifiers(&self) -> Option<(String, String)> {
        None
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
struct CheckedStore(Arc<keyring_core::mock::Store>);
impl CredentialStoreApi for CheckedStore {
    fn vendor(&self) -> String {
        "checked".into()
    }
    fn id(&self) -> String {
        "checked".into()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn build(
        &self,
        service: &str,
        user: &str,
        modifiers: Option<&HashMap<&str, &str>>,
    ) -> keyring_core::Result<Entry> {
        self.0
            .build(service, user, modifiers)
            .map(|entry| Entry::new_with_credential(Arc::new(CheckedEntry(entry))))
    }
}
#[test]
fn loads_and_mutations_share_process_coordination_without_read_gate_artifacts() {
    let store = Arc::new(CheckedStore(keyring_core::mock::Store::new().unwrap()));
    let root = tempfile::tempdir().unwrap();
    let gate = root.path().join("must-not-be-created/read-gate");
    let vault = CredentialVault::with_store_and_gate(store.clone(), gate.clone());
    let other = CredentialVault::with_store(store);
    let controller = "https://coordination.invalid/";
    let key = build_options_identity(controller, "job/fixture/").unwrap();
    assert!(vault.load(controller).unwrap().is_none());
    assert!(vault.load_build_options(&key).unwrap().is_none());
    assert!(!gate.parent().unwrap().exists());
    let pair = Credentials::new("fixture", "fixture-token").unwrap();
    assert!(other.save_if_absent(controller, &pair).unwrap());
    assert!(!other.save_if_absent(controller, &pair).unwrap());
    assert_eq!(
        vault.load(controller).unwrap().unwrap().username(),
        "fixture"
    );
    let options = BuildOptions::new("fixture-token", "fixture cause").unwrap();
    assert!(other.save_build_options_if_absent(&key, &options).unwrap());
    assert!(!other.save_build_options_if_absent(&key, &options).unwrap());
    assert_eq!(
        vault.load_build_options(&key).unwrap().unwrap().cause(),
        "fixture cause"
    );
    other.delete(controller).unwrap();
    other.delete_build_options(&key).unwrap();
    assert!(vault.load(controller).unwrap().is_none());
    assert!(vault.load_build_options(&key).unwrap().is_none());
    assert!(!gate.parent().unwrap().exists());
}
