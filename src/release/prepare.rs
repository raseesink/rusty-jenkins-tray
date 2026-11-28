//! Private owned app preparation. No installation, publisher approval or application launch.
use super::{
    Target, VerifiedRelease,
    package::{
        self, EntrySink, InspectionError, InspectionStorage, NativeInspectionStorage,
        PackageSummary,
    },
};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

/// Complete structural preparation only; native publisher verification must follow.
pub struct PreparedPackage {
    root: PathBuf,
    summary: PackageSummary,
    _private: tempfile::TempDir,
    pub(super) published_at: u64,
    pub(super) expires_at: u64,
}
impl PreparedPackage {
    pub fn path(&self) -> &Path {
        &self.root
    }
    pub fn summary(&self) -> &PackageSummary {
        &self.summary
    }
    pub(super) fn into_summary(self) -> PackageSummary {
        self.summary
    }
}
impl std::fmt::Debug for PreparedPackage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedPackage")
            .field("summary", &self.summary)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
impl PreparedPackage {
    // Synthetic ownership-only fixture; real package admission is tested through public APIs.
    pub(super) fn fixture(target: Target) -> Self {
        let private = tempfile::tempdir().unwrap();
        let root = private.path().join("synthetic-app");
        fs::create_dir(&root).unwrap();
        Self {
            root,
            summary: PackageSummary {
                version: "1.0.0".parse().unwrap(),
                target,
                entries: 0,
                expanded_bytes: 0,
            },
            _private: private,
            published_at: 1000,
            expires_at: 2000,
        }
    }
}

/// Trusted host operations: create new entries only under supplied private paths,
/// write exact bytes, strip privilege bits, synchronize, and never execute anything.
pub trait PreparationStorage {
    fn directory(&mut self, path: &Path) -> io::Result<()>;
    fn create(&mut self, path: &Path) -> io::Result<File>;
    fn write(&mut self, file: &mut File, bytes: &[u8]) -> io::Result<()>;
    fn permissions(&mut self, file: &File, executable: bool) -> io::Result<()>;
    fn sync(&mut self, file: &File) -> io::Result<()>;
}
pub struct NativePreparationStorage;
impl PreparationStorage for NativePreparationStorage {
    fn directory(&mut self, path: &Path) -> io::Result<()> {
        fs::create_dir(path)
    }
    fn create(&mut self, path: &Path) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(path)
    }
    fn write(&mut self, file: &mut File, bytes: &[u8]) -> io::Result<()> {
        file.write_all(bytes)
    }
    fn permissions(&mut self, file: &File, executable: bool) -> io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(if executable {
                0o755
            } else {
                0o644
            }))
        }
        #[cfg(not(unix))]
        {
            let _ = (file, executable);
            Ok(())
        }
    }
    fn sync(&mut self, file: &File) -> io::Result<()> {
        file.sync_all()
    }
}
impl VerifiedRelease {
    /// Blocking offline operation. The returned owner removes its private tree on Drop.
    pub fn prepare_package(
        &self,
        input: &mut dyn Read,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
    ) -> Result<PreparedPackage, InspectionError> {
        self.prepare_package_with_storage(
            input,
            now,
            cancelled,
            &mut NativeInspectionStorage,
            &mut NativePreparationStorage,
        )
    }
    /// Trusted host adapters only. Neither may be selected by archive metadata.
    pub fn prepare_package_with_storage(
        &self,
        input: &mut dyn Read,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
        inspection: &mut dyn InspectionStorage,
        files: &mut dyn PreparationStorage,
    ) -> Result<PreparedPackage, InspectionError> {
        let snapshot = package::private_snapshot(self, input, now, cancelled, inspection)?;
        let base = snapshot.private.path().join("payload");
        let mut extractor = Extractor {
            active: None,
            private: snapshot.private,
            base: base.clone(),
            directories: BTreeSet::new(),
            files,
            target: self.target(),
        };
        // Reader drops before output handles, which drop before the owned directory.
        let mut reader = snapshot.reader;
        extractor.files.directory(&base)?;
        let result =
            package::inspect_archive(self, reader.as_mut(), now, cancelled, &mut extractor);
        drop(reader);
        let summary = result?;
        let root = base.join(match self.target() {
            Target::WindowsX64 => "RustyJenkinsTray",
            _ => "Rusty Jenkins Tray.app",
        });
        Ok(PreparedPackage {
            root,
            summary,
            _private: extractor.private,
            published_at: self.published_at,
            expires_at: self.expires_at,
        })
    }
}
struct Extractor<'a> {
    active: Option<(File, bool)>,
    private: tempfile::TempDir,
    base: PathBuf,
    directories: BTreeSet<PathBuf>,
    files: &'a mut dyn PreparationStorage,
    target: Target,
}
impl EntrySink for Extractor<'_> {
    fn start(&mut self, name: &str, directory: bool, mode: u32) -> Result<(), InspectionError> {
        if name == "__MACOSX" || name.starts_with("__MACOSX/") {
            return Ok(());
        }
        let parts: Vec<_> = name.split('/').collect();
        let parent_count = parts.len() - usize::from(!directory);
        let mut parent = self.base.clone();
        for part in &parts[..parent_count] {
            parent.push(part);
            if self.directories.insert(parent.clone()) {
                self.files.directory(&parent)?;
            }
        }
        if !directory {
            let file = self.files.create(&self.base.join(name))?;
            self.active = Some((file, self.target != Target::WindowsX64 && mode & 0o111 != 0));
        }
        Ok(())
    }
    fn bytes(&mut self, bytes: &[u8]) -> Result<(), InspectionError> {
        if let Some((file, _)) = &mut self.active {
            self.files.write(file, bytes)?;
        }
        Ok(())
    }
    fn finish(&mut self) -> Result<(), InspectionError> {
        if let Some((file, executable)) = self.active.take() {
            self.files.permissions(&file, executable)?;
            self.files.sync(&file)?;
        }
        Ok(())
    }
}
