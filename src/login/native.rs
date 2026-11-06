use super::{Backend, Error, Platform, Service, Target};
#[cfg(target_os = "macos")]
use super::{FileStore, LABEL};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
#[cfg(target_os = "windows")]
mod windows;
/// All paths are captured at session construction. This function does not inspect or mutate registration.
pub fn service(configuration: Option<&Path>, directory: Option<&Path>) -> Result<Service, Error> {
    build(
        std::env::current_exe().ok(),
        configuration,
        directory,
        dirs::home_dir().as_deref(),
        crate::bundle::application_identifier().as_deref(),
    )
}
fn build(
    executable: Option<PathBuf>,
    configuration: Option<&Path>,
    directory: Option<&Path>,
    home: Option<&Path>,
    identifier: Option<&str>,
) -> Result<Service, Error> {
    let executable = executable
        .as_deref()
        .and_then(Path::to_str)
        .ok_or(Error::Unsupported)?;
    let configuration = configuration
        .and_then(Path::to_str)
        .ok_or(Error::Unsupported)?;
    let gate = directory
        .ok_or(Error::Unavailable)?
        .join("RustyJenkinsTray/login-management");
    #[cfg(target_os = "macos")]
    {
        if identifier != Some(crate::bundle::APP_ID) || !bundle_layout(Path::new(executable)) {
            return Err(Error::Unavailable);
        }
        let target = Target::new(Platform::Mac, executable, configuration)?;
        let path = home
            .ok_or(Error::Unavailable)?
            .join(format!("Library/LaunchAgents/{LABEL}.plist"));
        Ok(Service::new(Backend::new(
            target,
            Arc::new(FileStore::new(path)),
            gate,
        )))
    }
    #[cfg(target_os = "windows")]
    {
        let _ = (home, identifier);
        let target = Target::new(Platform::Windows, executable, configuration)?;
        Ok(Service::new(Backend::new(
            target,
            Arc::new(windows::RegistryStore::default()),
            gate,
        )))
    }
}
#[cfg(target_os = "macos")]
fn bundle_layout(executable: &Path) -> bool {
    executable
        .file_name()
        .is_some_and(|name| name == crate::bundle::APP_EXECUTABLE)
        && executable
            .parent()
            .is_some_and(|p| p.file_name().is_some_and(|n| n == "MacOS"))
        && executable
            .parent()
            .and_then(Path::parent)
            .is_some_and(|p| p.file_name().is_some_and(|n| n == "Contents"))
        && executable
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .is_some_and(|p| p.extension().is_some_and(|e| e == "app"))
}
#[cfg(test)]
#[path = "../../tests/support/login_native.rs"]
mod tests;
