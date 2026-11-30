//! Explicit OS credential storage. Credential mutations belong to their command
//! worker; never substitute anonymous access for a storage error.

use crate::{
    config::ControllerCertificate,
    jenkins::{JenkinsClient, ReadError, TransportOptions, directory_url, transport_error},
};
use keyring_core::{CredentialStore, Entry, Error};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fmt, sync::Arc, time::Duration};
use zeroize::Zeroizing;
mod build_options;
mod mutation;
pub use build_options::{BUILD_OPTIONS_SERVICE, BuildOptions, build_options_identity};

#[cfg(target_os = "macos")]
use apple_native_keyring_store::keychain::Store as PlatformStore;
#[cfg(target_os = "windows")]
use windows_native_keyring_store::Store as PlatformStore;

pub const SERVICE: &str = "RustyJenkinsTray.credentials.v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CredentialError {
    InvalidUrl,
    InvalidCredentials,
    Corrupt,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClientError {
    Credentials(CredentialError),
    Client(ReadError),
}

/// Intentionally has no Serialize implementation. Debug redacts both fields.
#[derive(Clone)]
pub struct Credentials {
    username: Zeroizing<String>,
    token: Zeroizing<String>,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Credentials([REDACTED])")
    }
}

impl Credentials {
    pub fn new(username: &str, token: &str) -> Result<Self, CredentialError> {
        if !valid(username, token) {
            return Err(CredentialError::InvalidCredentials);
        }
        Ok(Self {
            username: Zeroizing::new(username.into()),
            token: Zeroizing::new(token.into()),
        })
    }
    pub fn username(&self) -> &str {
        &self.username
    }
    pub fn token(&self) -> &str {
        &self.token
    }
}

#[derive(Clone)]
pub struct CredentialVault {
    store: Arc<CredentialStore>,
    gate: Option<std::path::PathBuf>,
}

impl CredentialVault {
    /// No global default and no fallback. Merely constructs the native provider;
    /// actual operations can still fail if the OS store is locked/unavailable.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn native() -> Result<Self, CredentialError> {
        mutation::native_vault(
            PlatformStore::new().map(|store| store as Arc<CredentialStore>),
            dirs::config_dir(),
        )
    }

    /// Explicit dependency injection for controlled hosts/tests, never a fallback.
    pub fn with_store(store: Arc<CredentialStore>) -> Self {
        Self { store, gate: None }
    }

    /// Explicit controlled-host coordination; production native construction uses the fixed OS location.
    pub fn with_store_and_gate(store: Arc<CredentialStore>, gate: std::path::PathBuf) -> Self {
        Self {
            store,
            gate: Some(gate),
        }
    }

    pub fn save(&self, controller: &str, credentials: &Credentials) -> Result<(), CredentialError> {
        let entry = self.entry(controller)?;
        let encoded = encode(credentials);
        self.write_secret(entry, &encoded, false).map(|_| ())
    }

    /// Keep existing opaque payloads unchanged, including unrecognized older values.
    pub fn save_if_absent(
        &self,
        controller: &str,
        credentials: &Credentials,
    ) -> Result<bool, CredentialError> {
        self.write_secret(self.entry(controller)?, &encode(credentials), true)
    }
    pub fn load(&self, controller: &str) -> Result<Option<Credentials>, CredentialError> {
        let _guard = mutation::process_guard();
        let entry = self.entry(controller)?;
        let bytes = match entry.get_secret() {
            Ok(bytes) => Zeroizing::new(bytes),
            Err(Error::NoEntry) => return Ok(None),
            Err(_) => return Err(CredentialError::Unavailable),
        };
        decode(&bytes).map(Some)
    }

    pub fn delete(&self, controller: &str) -> Result<(), CredentialError> {
        let _guard = self.mutation_guard()?;
        let entry = self.entry(controller)?;
        match entry.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(CredentialError::Unavailable),
        }
    }

    /// Only genuine absence produces an anonymous client. The returned client's
    /// owned credential strings also zeroize on drop; HTTP libraries may copy them.
    pub fn client(
        &self,
        controller: &str,
        timeout: Duration,
    ) -> Result<JenkinsClient, ClientError> {
        self.client_with_certificate(controller, timeout, None)
    }

    pub(crate) fn client_with_certificate(
        &self,
        controller: &str,
        timeout: Duration,
        certificate: Option<&ControllerCertificate>,
    ) -> Result<JenkinsClient, ClientError> {
        let credentials = self.load(controller).map_err(ClientError::Credentials)?;
        let pair = credentials.map(|value| (value.username().to_owned(), value.token().to_owned()));
        let root = certificate
            .map(|certificate| reqwest::Certificate::from_der(certificate.der()))
            .transpose();
        root.map_err(transport_error)
            .and_then(|root| {
                JenkinsClient::with_transport(
                    controller,
                    pair,
                    timeout,
                    TransportOptions {
                        roots: root.into_iter().collect(),
                        ..TransportOptions::default()
                    },
                )
            })
            .map_err(ClientError::Client)
    }

    fn entry(&self, controller: &str) -> Result<Entry, CredentialError> {
        let key = directory_url(controller).map_err(|_| CredentialError::InvalidUrl)?;
        self.scoped_entry(SERVICE, "controller:", key.as_str())
    }
    fn scoped_entry(
        &self,
        service: &str,
        prefix: &str,
        identity: &str,
    ) -> Result<Entry, CredentialError> {
        // Windows target names ignore case, but Jenkins context paths do not.
        // A fixed-width lowercase digest preserves identity on both platforms
        // without making URL length consume the native account-name limit.
        let mut account = String::from(prefix);
        let hex = b"0123456789abcdef";
        for byte in Sha256::digest(identity.as_bytes()) {
            account.push(char::from(hex[usize::from(byte >> 4)]));
            account.push(char::from(hex[usize::from(byte & 15)]));
        }
        self.store
            .build(service, &account, None)
            .map_err(unavailable)
    }
}

fn unavailable(_: Error) -> CredentialError {
    CredentialError::Unavailable
}

fn valid(username: &str, token: &str) -> bool {
    !username.trim().is_empty()
        && !token.trim().is_empty()
        && !username.contains(':')
        && !username.chars().any(char::is_control)
        && !token.chars().any(char::is_control)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    version: u32,
    username: Zeroizing<String>,
    token: Zeroizing<String>,
}

fn encode(credentials: &Credentials) -> Zeroizing<Vec<u8>> {
    let payload = Payload {
        version: 1,
        username: credentials.username.clone(),
        token: credentials.token.clone(),
    };
    Zeroizing::new(
        serde_json::to_vec(&payload)
            .expect("credential schema contains only JSON-serializable fields"),
    )
}

fn decode(bytes: &[u8]) -> Result<Credentials, CredentialError> {
    let payload: Payload = serde_json::from_slice(bytes).map_err(|_| CredentialError::Corrupt)?;
    if payload.version != 1 || !valid(&payload.username, &payload.token) {
        return Err(CredentialError::Corrupt);
    }
    Ok(Credentials {
        username: payload.username,
        token: payload.token,
    })
}
