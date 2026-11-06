//! Serialize cooperating conditional and unconditional vault mutations.
use super::*;
use crate::desktop::instance::InstanceGuard;
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};
static MUTATIONS: Mutex<()> = Mutex::new(());

pub(super) struct Guard {
    _process: MutexGuard<'static, ()>,
    _native: Option<InstanceGuard>,
}
pub(super) fn native_vault(
    store: Result<Arc<CredentialStore>, Error>,
    directory: Option<PathBuf>,
) -> Result<CredentialVault, CredentialError> {
    let mut vault = CredentialVault::with_store(store.map_err(unavailable)?);
    vault.gate = Some(native_gate(directory)?);
    Ok(vault)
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
        let local = MUTATIONS.lock().unwrap_or_else(PoisonError::into_inner);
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
        assert!(matches!(
            native_vault(Err(Error::NoEntry), None),
            Err(CredentialError::Unavailable)
        ));
        assert!(matches!(
            native_vault(Ok(keyring_core::mock::Store::new().unwrap()), None),
            Err(CredentialError::Unavailable)
        ));
        let root = tempfile::tempdir().unwrap();
        let gate = native_gate(Some(root.path().into())).unwrap();
        let guard = InstanceGuard::acquire(&gate).unwrap().unwrap();
        let mut vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
        vault.gate = Some(gate.clone());
        let pair = Credentials::new("user", "secret").unwrap();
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
}
