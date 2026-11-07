//! Cooperating session ownership; retain the OS handle, never delete a live lock inode.
use std::{
    fs::{self, File, TryLockError},
    io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstanceError;
impl std::fmt::Display for InstanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Unable to secure exclusive settings ownership. Check the settings folder and try again.")
    }
}
impl std::error::Error for InstanceError {}
impl From<io::Error> for InstanceError {
    fn from(_: io::Error) -> Self {
        Self
    }
}

pub struct InstanceGuard {
    file: File,
    configuration: PathBuf,
}
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        // Release explicitly even if a concurrent spawn briefly inherited the descriptor.
        // Closing our handle remains the fallback if unlocking itself fails.
        let _ = self.file.unlock();
    }
}
impl InstanceGuard {
    /// None means another cooperating process owns this exact resolved target.
    pub fn acquire(path: &Path) -> Result<Option<Self>, InstanceError> {
        let configuration = resolve(path)?;
        let mut name = configuration
            .file_name()
            .ok_or(InstanceError)?
            .to_os_string();
        let folded = name.to_string_lossy().to_ascii_lowercase();
        if folded.ends_with(".instance.lock") || folded.ends_with(".startup-journal") {
            return Err(InstanceError);
        }
        name.push(".instance.lock");
        let artifact = configuration.with_file_name(name);
        match fs::symlink_metadata(&artifact) {
            Ok(metadata) if !metadata.is_file() => return Err(InstanceError),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(artifact)?;
        let result = file.try_lock();
        finish_lock(file, configuration, result)
    }
    pub fn configuration_path(&self) -> &Path {
        &self.configuration
    }
}
fn resolve(path: &Path) -> Result<PathBuf, InstanceError> {
    let absolute = std::path::absolute(path)?;
    let parent = absolute.parent().ok_or(InstanceError)?;
    fs::create_dir_all(parent)?;
    let name = absolute.file_name().ok_or(InstanceError)?;
    match fs::symlink_metadata(&absolute) {
        Ok(_) => {
            let resolved = fs::canonicalize(&absolute)?;
            if !fs::metadata(&resolved)?.is_file() {
                return Err(InstanceError);
            }
            Ok(resolved)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::canonicalize(parent)
            .map(|parent| parent.join(name))
            .map_err(Into::into),
        Err(error) => Err(error.into()),
    }
}
fn finish_lock(
    file: File,
    configuration: PathBuf,
    result: Result<(), TryLockError>,
) -> Result<Option<InstanceGuard>, InstanceError> {
    match result {
        Ok(()) => Ok(Some(InstanceGuard {
            file,
            configuration,
        })),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}
#[cfg(test)]
#[path = "../../tests/support/instance.rs"]
mod tests;
