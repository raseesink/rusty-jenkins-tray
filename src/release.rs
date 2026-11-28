//! Offline signed metadata validation. No configured publisher key or update endpoint.
use ed25519_dalek::{Signature, VerifyingKey};
use reqwest::Url;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt};

pub mod artifact;
pub mod download;
pub mod manifest;
pub mod package;
pub mod prepare;
pub mod publisher;
pub mod service;
pub mod transport;

pub const SIGNING_PREFIX: &[u8] = b"RustyJenkinsTray release manifest v1\n";
pub const MAX_MANIFEST_BYTES: usize = 65536;
const MAX_ARCHIVE_BYTES: u64 = 2147483648;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetadataError {
    Size,
    Signature,
    Document,
    Identity,
    Freshness,
    Version,
    CurrentVersion,
    Artifacts,
    NoArtifact,
}
impl fmt::Display for MetadataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Size => "Release metadata exceeds the size limit.",
            Self::Signature => "Release metadata signature is not trusted.",
            Self::Document => "Release metadata has an unsupported document format.",
            Self::Identity => {
                "Release metadata does not identify the supported application/channel."
            }
            Self::Freshness => {
                "Release metadata is not currently valid. Check the clock or retry later."
            }
            Self::Version => "Release metadata does not identify a stable release version.",
            Self::CurrentVersion => "The installed application version is invalid.",
            Self::Artifacts => "Release metadata contains invalid or ambiguous artifacts.",
            Self::NoArtifact => "This release has no artifact for the requested platform.",
        })
    }
}
impl std::error::Error for MetadataError {}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, Hash, PartialEq)]
pub enum Target {
    #[serde(rename = "aarch64-apple-darwin")]
    MacArm64,
    #[serde(rename = "x86_64-apple-darwin")]
    MacX64,
    #[serde(rename = "x86_64-pc-windows-msvc")]
    WindowsX64,
}
impl Target {
    fn format(self) -> ArchiveFormat {
        match self {
            Self::MacArm64 | Self::MacX64 => ArchiveFormat::MacApp,
            Self::WindowsX64 => ArchiveFormat::WindowsPortable,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Eq, PartialEq)]
enum ArchiveFormat {
    #[serde(rename = "macos-app-zip")]
    MacApp,
    #[serde(rename = "windows-portable-zip")]
    WindowsPortable,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    schema: u32,
    application_id: String,
    channel: String,
    version: String,
    published_unix_seconds: u64,
    expires_unix_seconds: u64,
    artifacts: Vec<Artifact>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Artifact {
    target: Target,
    format: ArchiveFormat,
    url: String,
    size: u64,
    sha256: String,
}

/// Authenticated metadata only: artifact bytes and OS publisher signing remain unverified.
#[derive(Clone, Debug)]
pub struct VerifiedRelease {
    version: Version,
    target: Target,
    url: Url,
    size: u64,
    sha256: [u8; 32],
    published_at: u64,
    expires_at: u64,
}
impl VerifiedRelease {
    pub fn version(&self) -> &Version {
        &self.version
    }
    pub fn target(&self) -> Target {
        self.target
    }
    pub fn url(&self) -> &Url {
        &self.url
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn sha256(&self) -> &[u8; 32] {
        &self.sha256
    }
    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }
}

/// Verify exact bytes against an independently trusted public key and caller-provided time.
pub fn verify_release(
    bytes: &[u8],
    signature: &[u8; 64],
    trusted_key: &[u8; 32],
    installed_version: &str,
    target: Target,
    now_unix_seconds: u64,
) -> Result<Option<VerifiedRelease>, MetadataError> {
    let (document, version) = authenticate(bytes, signature, trusted_key, now_unix_seconds)?;
    let installed = Version::parse(installed_version).map_err(|_| MetadataError::CurrentVersion)?;
    let selected = validate_artifacts(document, &version)?
        .into_iter()
        .find(|artifact| artifact.target == target)
        .ok_or(MetadataError::NoArtifact)?;
    if version.cmp_precedence(&installed).is_gt() {
        Ok(Some(selected))
    } else {
        Ok(None)
    }
}

fn authenticate(
    bytes: &[u8],
    signature: &[u8; 64],
    trusted_key: &[u8; 32],
    now_unix_seconds: u64,
) -> Result<(Document, Version), MetadataError> {
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(MetadataError::Size);
    }
    let key = VerifyingKey::from_bytes(trusted_key).map_err(|_| MetadataError::Signature)?;
    let message = [SIGNING_PREFIX, bytes].concat();
    key.verify_strict(&message, &Signature::from_bytes(signature))
        .map_err(|_| MetadataError::Signature)?;
    let document: Document = serde_json::from_slice(bytes).map_err(|_| MetadataError::Document)?;
    if document.schema != 1
        || document.application_id != crate::bundle::APP_ID
        || document.channel != "stable"
    {
        return Err(MetadataError::Identity);
    }
    validate_validity(
        document.published_unix_seconds,
        document.expires_unix_seconds,
        now_unix_seconds,
    )?;
    let version = stable_version(&document.version)?;
    Ok((document, version))
}

fn validate_artifacts(
    document: Document,
    version: &Version,
) -> Result<Vec<VerifiedRelease>, MetadataError> {
    if document.artifacts.is_empty() || document.artifacts.len() > 16 {
        return Err(MetadataError::Artifacts);
    }
    let mut seen = HashSet::new();
    let mut releases = Vec::with_capacity(document.artifacts.len());
    for artifact in document.artifacts {
        if !seen.insert(artifact.target)
            || artifact.format != artifact.target.format()
            || artifact.size == 0
            || artifact.size > MAX_ARCHIVE_BYTES
        {
            return Err(MetadataError::Artifacts);
        }
        let url = download_url(&artifact.url)?;
        let sha256 = digest(&artifact.sha256)?;
        releases.push(VerifiedRelease {
            version: version.clone(),
            target: artifact.target,
            url,
            size: artifact.size,
            sha256,
            published_at: document.published_unix_seconds,
            expires_at: document.expires_unix_seconds,
        });
    }
    Ok(releases)
}

fn validate_validity(published: u64, expires: u64, now: u64) -> Result<(), MetadataError> {
    if published > now
        || expires <= now
        || expires <= published
        || expires.saturating_sub(published) > 604800
    {
        return Err(MetadataError::Freshness);
    }
    Ok(())
}

fn stable_version(raw: &str) -> Result<Version, MetadataError> {
    let version = Version::parse(raw).map_err(|_| MetadataError::Version)?;
    if !version.pre.is_empty() || !version.build.is_empty() {
        return Err(MetadataError::Version);
    }
    Ok(version)
}

fn download_url(raw: &str) -> Result<Url, MetadataError> {
    if raw
        .chars()
        .any(|ch| ch.is_whitespace() || ch.is_control() || ch == '\\')
    {
        return Err(MetadataError::Artifacts);
    }
    let (scheme, rest) = raw.split_once("://").ok_or(MetadataError::Artifacts)?;
    if !scheme.eq_ignore_ascii_case("https") {
        return Err(MetadataError::Artifacts);
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.is_empty() || authority.contains('@') {
        return Err(MetadataError::Artifacts);
    }
    let url = Url::parse(raw).map_err(|_| MetadataError::Artifacts)?;
    if url.query().is_some() || url.fragment().is_some() || url.port_or_known_default() != Some(443)
    {
        return Err(MetadataError::Artifacts);
    }
    Ok(url)
}

fn digest(text: &str) -> Result<[u8; 32], MetadataError> {
    if text.len() != 64 {
        return Err(MetadataError::Artifacts);
    }
    let mut result = [0; 32];
    for (index, pair) in text.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        result[index] = digit(pair[0])? * 16 + digit(pair[1])?;
    }
    Ok(result)
}

fn digit(byte: u8) -> Result<u8, MetadataError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        _ => Err(MetadataError::Artifacts),
    }
}
