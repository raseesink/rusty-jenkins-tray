use super::ConfigError;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use x509_parser::parse_x509_certificate;

pub(crate) const MAX_CONTROLLER_CERTIFICATE_PEM_BYTES: usize = 32 * 1024;

/// One public CA certificate, canonicalized to DER for equality and fingerprinting.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControllerCertificate(Arc<[u8]>);

impl ControllerCertificate {
    pub fn from_pem(pem: &str) -> Result<Self, ConfigError> {
        if pem.len() > MAX_CONTROLLER_CERTIFICATE_PEM_BYTES {
            return Err(ConfigError::InvalidCertificate);
        }
        let body = pem
            .trim()
            .strip_prefix("-----BEGIN CERTIFICATE-----")
            .and_then(|body| body.strip_suffix("-----END CERTIFICATE-----"))
            .ok_or(ConfigError::InvalidCertificate)?;
        let base64: Vec<_> = body
            .bytes()
            .filter(|byte| !byte.is_ascii_whitespace())
            .collect();
        let der = STANDARD
            .decode(base64)
            .map_err(|_| ConfigError::InvalidCertificate)?;
        let (remaining, cert) =
            parse_x509_certificate(&der).map_err(|_| ConfigError::InvalidCertificate)?;
        let constraints = cert
            .basic_constraints()
            .map_err(|_| ConfigError::InvalidCertificate)?;
        let usage = cert
            .key_usage()
            .map_err(|_| ConfigError::InvalidCertificate)?;
        if !remaining.is_empty()
            || !constraints.is_some_and(|extension| extension.value.ca)
            || usage.is_some_and(|extension| !extension.value.key_cert_sign())
        {
            return Err(ConfigError::InvalidCertificate);
        }
        Ok(Self(der.into()))
    }

    pub(crate) fn der(&self) -> &[u8] {
        &self.0
    }

    pub fn fingerprint(&self) -> String {
        Sha256::digest(&self.0)
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect::<Vec<_>>()
            .join(":")
    }

    pub(super) fn pem(&self) -> String {
        format!(
            "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----",
            STANDARD.encode(&self.0)
        )
    }
}
