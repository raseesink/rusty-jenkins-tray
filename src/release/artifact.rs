//! Byte integrity and ordinary file publication, without HTTP, extraction or installation.
use super::VerifiedRelease;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
use tempfile::NamedTempFile;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArtifactError {
    Destination,
    Exists,
    Read,
    Size,
    Digest,
    Storage,
    Cancelled,
    Freshness,
}
impl std::fmt::Display for ArtifactError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Destination => "Choose an unused .zip destination under an existing folder.",
            Self::Exists => "The artifact destination already exists.",
            Self::Read => "Unable to read the release artifact.",
            Self::Size => "Release artifact size does not match authenticated metadata.",
            Self::Digest => "Release artifact SHA-256 does not match authenticated metadata.",
            Self::Storage => "Unable to stage or publish the release artifact.",
            Self::Cancelled => "Release artifact verification was cancelled.",
            Self::Freshness => "Release metadata is outside its signed validity interval.",
        })
    }
}
impl std::error::Error for ArtifactError {}

/// Trusted storage adapter. Implementations must stage privately beside the destination,
/// synchronize content and publish without replacement; never accept an adapter from metadata.
/// The shared engine enforces byte integrity and control checks before invoking publication.
pub trait ArtifactStorage {
    fn stage(&mut self, parent: &Path) -> io::Result<NamedTempFile>;
    fn sync(&mut self, file: &NamedTempFile) -> io::Result<()>;
    fn publish(&mut self, file: NamedTempFile, output: &Path) -> Result<(), ArtifactError>;
}
/// Native private temporary files with synchronized, non-replacing publication.
pub struct NativeArtifactStorage;
impl ArtifactStorage for NativeArtifactStorage {
    fn stage(&mut self, parent: &Path) -> io::Result<NamedTempFile> {
        tempfile::Builder::new()
            .prefix(".rusty-artifact-")
            .tempfile_in(parent)
    }
    fn sync(&mut self, file: &NamedTempFile) -> io::Result<()> {
        file.as_file().sync_all()
    }
    fn publish(&mut self, file: NamedTempFile, output: &Path) -> Result<(), ArtifactError> {
        file.persist_noclobber(output).map(|_| ()).map_err(|error| {
            if error.error.kind() == io::ErrorKind::AlreadyExists {
                ArtifactError::Exists
            } else {
                ArtifactError::Storage
            }
        })
    }
}

impl VerifiedRelease {
    /// Stream and publish exact authenticated bytes. The reader must impose its own deadline.
    /// The destination's parent must exist and be controlled by the caller.
    /// Success is byte integrity at publication, not ZIP/OS-signing or installation approval.
    pub fn publish_artifact(
        &self,
        input: &mut dyn Read,
        output: &Path,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
    ) -> Result<(), ArtifactError> {
        self.publish_artifact_with_storage(
            input,
            output,
            now,
            cancelled,
            &mut NativeArtifactStorage,
        )
    }

    /// Use a trusted custom storage adapter, subject to the ArtifactStorage contract.
    /// Ordinary callers should use `publish_artifact` and its native storage implementation.
    pub fn publish_artifact_with_storage(
        &self,
        input: &mut dyn Read,
        output: &Path,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
        storage: &mut dyn ArtifactStorage,
    ) -> Result<(), ArtifactError> {
        publish_with(self, input, output, now, cancelled, storage)
    }
}

pub(crate) fn control(
    release: &VerifiedRelease,
    now: &mut dyn FnMut() -> u64,
    cancelled: &AtomicBool,
) -> Result<(), ArtifactError> {
    if cancelled.load(Ordering::Acquire) {
        return Err(ArtifactError::Cancelled);
    }
    let now = now();
    if now < release.published_at || now >= release.expires_at {
        return Err(ArtifactError::Freshness);
    }
    Ok(())
}

fn publish_with(
    release: &VerifiedRelease,
    input: &mut dyn Read,
    output: &Path,
    now: &mut dyn FnMut() -> u64,
    cancelled: &AtomicBool,
    files: &mut dyn ArtifactStorage,
) -> Result<(), ArtifactError> {
    control(release, now, cancelled)?;
    if output.extension().and_then(|extension| extension.to_str()) != Some("zip")
        || output.file_name().is_none()
    {
        return Err(ArtifactError::Destination);
    }
    match fs::symlink_metadata(output) {
        Ok(_) => return Err(ArtifactError::Exists),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Err(ArtifactError::Storage),
    }
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = files.stage(parent).map_err(|_| ArtifactError::Storage)?;
    let mut buffer = [0; 65536];
    let mut count = 0u64;
    let mut hash = Sha256::new();
    loop {
        control(release, now, cancelled)?;
        let capacity = (release.size - count + 1).min(buffer.len() as u64) as usize;
        let read = match input.read(&mut buffer[..capacity]) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(ArtifactError::Read),
        };
        count += read as u64;
        if count > release.size {
            return Err(ArtifactError::Size);
        }
        file.write_all(&buffer[..read])
            .map_err(|_| ArtifactError::Storage)?;
        hash.update(&buffer[..read]);
    }
    control(release, now, cancelled)?;
    if count != release.size {
        return Err(ArtifactError::Size);
    }
    let digest: [u8; 32] = hash.finalize().into();
    if digest != release.sha256 {
        return Err(ArtifactError::Digest);
    }
    files.sync(&file).map_err(|_| ArtifactError::Storage)?;
    control(release, now, cancelled)?;
    files.publish(file, output)
}
