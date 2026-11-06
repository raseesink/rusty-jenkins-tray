use super::*;
use rusty_jenkins_tray::release::artifact::{
    ArtifactError, ArtifactStorage as Files, NativeArtifactStorage as NativeFiles,
};
use std::{cell::Cell, path::PathBuf};
use tempfile::NamedTempFile;

fn release() -> VerifiedRelease {
    verified(b"archive")
}

#[derive(Clone, Copy)]
enum Mode {
    ReadOnly,
    SyncFail,
    PublishFail,
    Expire,
    Cancel,
    Race,
}
struct Faults<'a> {
    mode: Mode,
    now: &'a Cell<u64>,
    cancelled: &'a AtomicBool,
    output: PathBuf,
    publications: usize,
}
impl Files for Faults<'_> {
    fn stage(&mut self, parent: &Path) -> io::Result<NamedTempFile> {
        let file = NativeFiles.stage(parent)?;
        if matches!(self.mode, Mode::ReadOnly) {
            let readonly = fs::File::open(file.path())?;
            return Ok(NamedTempFile::from_parts(readonly, file.into_temp_path()));
        }
        Ok(file)
    }
    fn sync(&mut self, file: &NamedTempFile) -> io::Result<()> {
        NativeFiles.sync(file)?;
        match self.mode {
            Mode::SyncFail => return Err(io::Error::other("private sync path/payload")),
            Mode::Expire => self.now.set(2000),
            Mode::Cancel => self.cancelled.store(true, Ordering::Release),
            Mode::Race => fs::write(&self.output, b"competing data")?,
            _ => {}
        }
        Ok(())
    }
    fn publish(&mut self, file: NamedTempFile, output: &Path) -> Result<(), ArtifactError> {
        self.publications += 1;
        if matches!(self.mode, Mode::PublishFail) {
            return NativeFiles.publish(file, &output.parent().unwrap().join("absent/release.zip"));
        }
        NativeFiles.publish(file, output)
    }
}

#[test]
fn storage_and_final_control_faults_discard_staging_and_preserve_the_competitor() {
    for (mode, error, publications) in [
        (Mode::ReadOnly, ArtifactError::Storage, 0),
        (Mode::SyncFail, ArtifactError::Storage, 0),
        (Mode::PublishFail, ArtifactError::Storage, 1),
        (Mode::Expire, ArtifactError::Freshness, 0),
        (Mode::Cancel, ArtifactError::Cancelled, 0),
        (Mode::Race, ArtifactError::Exists, 1),
    ] {
        let root = tempfile::tempdir().unwrap();
        let now = Cell::new(1500);
        let cancelled = AtomicBool::new(false);
        let output = root.path().join("release.zip");
        let mut files = Faults {
            mode,
            now: &now,
            cancelled: &cancelled,
            output: output.clone(),
            publications: 0,
        };
        assert_eq!(
            release().publish_artifact_with_storage(
                &mut b"archive".as_slice(),
                &output,
                &mut || now.get(),
                &cancelled,
                &mut files
            ),
            Err(error)
        );
        assert_eq!(files.publications, publications);
        if matches!(mode, Mode::Race) {
            assert_eq!(fs::read(&output).unwrap(), b"competing data");
            assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        } else {
            assert!(!output.exists());
            assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
        }
    }
}

#[test]
fn cancellation_observed_at_eof_prevents_synchronization() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("release.zip");
    let cancelled = AtomicBool::new(false);
    let now = Cell::new(1500);
    let mut source = b"archive".as_slice();
    let mut reader = Reader(|buffer: &mut [u8]| {
        if source.is_empty() {
            cancelled.store(true, Ordering::Release);
        }
        source.read(buffer)
    });
    let mut files = Faults {
        mode: Mode::SyncFail,
        now: &now,
        cancelled: &cancelled,
        output: output.clone(),
        publications: 0,
    };
    assert_eq!(
        release().publish_artifact_with_storage(
            &mut reader,
            &output,
            &mut || now.get(),
            &cancelled,
            &mut files
        ),
        Err(ArtifactError::Cancelled)
    );
    assert_eq!(files.publications, 0);
    empty(root.path());
}
