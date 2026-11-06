//! Explicit original settings migration; call I/O and vault work off the UI thread.
use crate::{
    config::{ConfigStore, Configuration},
    credentials::{
        BuildOptions, CredentialError, CredentialVault, Credentials, build_options_identity,
    },
    legacy_import::{self, ImportCandidate, SourceFormat},
};
use std::{fs::File, io::Read, path::Path};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Source,
    Decode(legacy_import::ImportError),
    Conflict,
    Changed,
    Settings,
    Vault,
    InvalidCandidate,
    Worker,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Source=>"Unable to read a regular source file.",
            Self::Decode(_)=>"The source is invalid, unsupported or exceeds import limits.",
            Self::Conflict=>"A source server is already configured. No import was applied.",
            Self::Changed=>"Destination settings changed. Inspect the source again before retrying.",
            Self::Settings=>"Unable to save imported settings.",
            Self::Vault=>"Secure storage failed. The failed call may have taken effect.",
            Self::InvalidCandidate=>"The import candidate has inconsistent secret identities.",
            Self::Worker=>"Import outcome is uncertain. Restart before editing settings; settings or credentials may have changed.",
        })
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Choices {
    pub secrets: bool,
    pub preferences: bool,
}
impl Default for Choices {
    fn default() -> Self {
        Self {
            secrets: true,
            preferences: false,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Receipt {
    pub stored: usize,
    pub kept: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Failure {
    pub error: Error,
    pub receipt: Receipt,
}
pub struct Committed {
    pub store: ConfigStore,
    pub receipt: Receipt,
}
pub trait ImportVault: Send {
    fn credentials(
        &mut self,
        controller: &str,
        value: &Credentials,
    ) -> Result<bool, CredentialError>;
    fn options(&mut self, identity: &str, value: &BuildOptions) -> Result<bool, CredentialError>;
}
impl ImportVault for CredentialVault {
    fn credentials(&mut self, c: &str, v: &Credentials) -> Result<bool, CredentialError> {
        self.save_if_absent(c, v)
    }
    fn options(&mut self, i: &str, v: &BuildOptions) -> Result<bool, CredentialError> {
        self.save_build_options_if_absent(i, v)
    }
}
impl ImportVault for Option<CredentialVault> {
    fn credentials(&mut self, c: &str, v: &Credentials) -> Result<bool, CredentialError> {
        self.as_mut()
            .ok_or(CredentialError::Unavailable)?
            .credentials(c, v)
    }
    fn options(&mut self, i: &str, v: &BuildOptions) -> Result<bool, CredentialError> {
        self.as_mut()
            .ok_or(CredentialError::Unavailable)?
            .options(i, v)
    }
}

pub fn read_source(path: &Path) -> Result<ImportCandidate, Error> {
    read_source_with_format(path, SourceFormat::Json)
}
pub fn read_source_with_format(
    path: &Path,
    format: SourceFormat,
) -> Result<ImportCandidate, Error> {
    if !std::fs::symlink_metadata(path)
        .map_err(|_| Error::Source)?
        .is_file()
    {
        return Err(Error::Source);
    }
    let mut file = File::open(path).map_err(|_| Error::Source)?;
    read_candidate(&mut file, format)
}
fn read_candidate(reader: &mut dyn Read, format: SourceFormat) -> Result<ImportCandidate, Error> {
    let mut bytes = Zeroizing::new(Vec::new());
    reader
        .take((legacy_import::MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Source)?;
    legacy_import::decode_with_format(&bytes, format).map_err(Error::Decode)
}

pub fn commit(
    path: &Path,
    expected: &Configuration,
    candidate: ImportCandidate,
    choices: Choices,
    vault: &mut dyn ImportVault,
) -> Result<Committed, Failure> {
    let mut receipt = Receipt::default();
    commit_inner(path, expected, candidate, choices, vault, &mut receipt)
        .map_err(|error| Failure { error, receipt })
}
fn open_expected(path: &Path, expected: &Configuration) -> Result<ConfigStore, Error> {
    let store = ConfigStore::open(path).map_err(|_| Error::Settings)?;
    if store.config() != expected {
        return Err(Error::Changed);
    }
    Ok(store)
}
fn commit_inner(
    path: &Path,
    expected: &Configuration,
    candidate: ImportCandidate,
    choices: Choices,
    vault: &mut dyn ImportVault,
    receipt: &mut Receipt,
) -> Result<Committed, Error> {
    open_expected(path, expected)?;
    if candidate
        .credentials
        .keys()
        .any(|key| !candidate.configuration.servers().contains_key(key))
        || candidate.build_options.keys().any(|key| {
            !candidate
                .configuration
                .servers()
                .get(&key.controller)
                .is_some_and(|s| s.selected.contains_key(&key.relative_url))
        })
    {
        return Err(Error::InvalidCandidate);
    }
    let mut options = Vec::new();
    for (key, value) in candidate.build_options {
        let identity = build_options_identity(&key.controller, &key.relative_url)
            .map_err(|_| Error::InvalidCandidate)?;
        options.push((identity, value));
    }
    let mut merged = expected.clone();
    merged
        .merge_import(&candidate.configuration, choices.preferences)
        .map_err(|error| match error {
            crate::config::ConfigError::DuplicateServer => Error::Conflict,
            _ => Error::InvalidCandidate,
        })?;
    if choices.secrets {
        for (controller, value) in candidate.credentials {
            record(vault.credentials(&controller, &value), receipt)?;
        }
        for (identity, value) in options {
            record(vault.options(&identity, &value), receipt)?;
        }
    }
    let mut store = open_expected(path, expected)?;
    store
        .update(|config| {
            *config = merged;
            Ok(())
        })
        .map_err(|_| Error::Settings)?;
    Ok(Committed {
        store,
        receipt: *receipt,
    })
}
fn record(result: Result<bool, CredentialError>, receipt: &mut Receipt) -> Result<(), Error> {
    if result.map_err(|_| Error::Vault)? {
        receipt.stored += 1;
    } else {
        receipt.kept += 1;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failing_source_reads_are_closed_and_bounded() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("private"))
            }
        }
        assert_eq!(
            read_candidate(&mut Broken, SourceFormat::Json).unwrap_err(),
            Error::Source
        );
    }
}
