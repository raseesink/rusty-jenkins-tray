//! Coordinate process reads with mutations; native mutations retain their OS gate.
use super::*;
use crate::desktop::instance::InstanceGuard;
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};
static MUTATIONS: Mutex<()> = Mutex::new(());
pub(super) fn process_guard() -> MutexGuard<'static, ()> {
    MUTATIONS.lock().unwrap_or_else(PoisonError::into_inner)
}
#[cfg(test)]
#[path = "../../tests/support/vault_coordination.rs"]
mod coordination_tests;

pub(super) struct Guard {
    // Fields drop in declaration order: release the OS gate before local waiters wake.
    _native: Option<InstanceGuard>,
    _process: MutexGuard<'static, ()>,
}
pub(super) fn native_vault(
    store: Result<Arc<CredentialStore>, Error>,
    directory: Option<PathBuf>,
) -> Result<CredentialVault, CredentialError> {
    Ok(CredentialVault::with_store_and_gate(
        store.map_err(unavailable)?,
        native_gate(directory)?,
    ))
}
pub(super) fn native_gate(directory: Option<PathBuf>) -> Result<PathBuf, CredentialError> {
    directory
        .map(|p| p.join("RustyJenkinsTray/vault-mutations"))
        .ok_or(CredentialError::Unavailable)
}
fn native_guard(path: Option<&Path>) -> Result<Option<InstanceGuard>, CredentialError> {
    match path {
        Some(path) => InstanceGuard::acquire(path)
            .map_err(|_| CredentialError::Unavailable)?
            .map(Some)
            .ok_or(CredentialError::Unavailable),
        None => Ok(None),
    }
}
impl CredentialVault {
    pub(super) fn mutation_guard(&self) -> Result<Guard, CredentialError> {
        let local = process_guard();
        let native = native_guard(self.gate.as_deref())?;
        Ok(Guard {
            _process: local,
            _native: native,
        })
    }
    pub(super) fn write_secret(
        &self,
        entry: Entry,
        bytes: &[u8],
        keep: bool,
    ) -> Result<bool, CredentialError> {
        let _guard = self.mutation_guard()?;
        if keep {
            match entry.get_secret() {
                Ok(bytes) => {
                    let _bytes = Zeroizing::new(bytes);
                    return Ok(false);
                }
                Err(Error::NoEntry) => {}
                Err(_) => return Err(CredentialError::Unavailable),
            }
        }
        entry.set_secret(bytes).map_err(unavailable)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_gate_contention_and_invalid_locations_do_not_mutate() {
        assert_eq!(native_gate(None), Err(CredentialError::Unavailable));
        assert_eq!(
            native_vault(Err(Error::NoEntry), None).err(),
            Some(CredentialError::Unavailable)
        );
        assert_eq!(
            native_vault(Ok(keyring_core::mock::Store::new().unwrap()), None).err(),
            Some(CredentialError::Unavailable)
        );
        let root = tempfile::tempdir().unwrap();
        let gate = native_gate(Some(root.path().into())).unwrap();
        let guard = InstanceGuard::acquire(&gate).unwrap().unwrap();
        let mut vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
        vault.gate = Some(gate.clone());
        let pair = Credentials::new("user", "secret").unwrap();
        assert!(vault.save_if_absent("invalid", &pair).is_err());
        assert!(
            vault
                .save_build_options_if_absent("invalid", &BuildOptions::new("secret", "").unwrap())
                .is_err()
        );
        assert_eq!(
            vault.save_if_absent("https://gate.example/", &pair),
            Err(CredentialError::Unavailable)
        );
        assert!(vault.load("https://gate.example/").unwrap().is_none());
        assert_eq!(
            vault.delete("https://gate.example/"),
            Err(CredentialError::Unavailable)
        );
        let identity = build_options_identity("https://gate.example/", "job/x/").unwrap();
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
        assert!(
            !vault
                .save_if_absent("https://gate.example/", &pair)
                .unwrap()
        );
        vault.delete("https://gate.example/").unwrap();
        let blocked = root.path().join("not-a-directory");
        std::fs::write(&blocked, b"x").unwrap();
        vault.gate = Some(blocked.join("gate"));
        assert_eq!(
            vault.save("https://gate.example/", &pair),
            Err(CredentialError::Unavailable)
        );
    }
    #[test]
    fn concurrent_native_mutations_release_the_os_gate_before_waking_local_waiters() {
        let root = tempfile::tempdir().unwrap();
        let mut vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
        vault.gate = Some(root.path().join("shared"));
        let threads: Vec<_> = (0..8)
            .map(|worker| {
                let vault = vault.clone();
                std::thread::spawn(move || {
                    for item in 0..64 {
                        let controller = format!("https://worker{worker}.example/{item}/");
                        let pair = Credentials::new("user", "secret").unwrap();
                        assert!(vault.save_if_absent(&controller, &pair).unwrap());
                        vault.delete(&controller).unwrap();
                    }
                })
            })
            .collect();
        for worker in threads {
            worker.join().unwrap();
        }
    }
    #[test]
    fn unreadable_existing_entry_is_not_overwritten() {
        use keyring_core::api::CredentialStoreApi;
        let store = keyring_core::mock::Store::new().unwrap();
        let vault = CredentialVault::with_store(store.clone());
        let pair = Credentials::new("user", "secret").unwrap();
        vault.save("https://failed.example/", &pair).unwrap();
        let entry = store
            .search(&std::collections::HashMap::from([("service", SERVICE)]))
            .unwrap()
            .pop()
            .unwrap();
        entry
            .as_any()
            .downcast_ref::<keyring_core::mock::Cred>()
            .unwrap()
            .set_error(Error::PlatformFailure(Box::new(std::io::Error::other(
                "private",
            ))));
        assert_eq!(
            vault.save_if_absent("https://failed.example/", &pair),
            Err(CredentialError::Unavailable)
        );
    }
}
