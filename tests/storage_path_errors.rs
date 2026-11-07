use rusty_jenkins_tray::{diagnostics::startup::StartupJournal, release::artifact::ArtifactError};
use std::{io::Cursor, path::Path, sync::atomic::AtomicBool};
#[path = "support/release_artifact_fixture.rs"]
mod fixture;

#[test]
fn invalid_storage_paths_fail_without_publishing() {
    assert!(StartupJournal::start(Path::new("invalid\0.json")).is_err());
    let bytes = b"fixture";
    let release = fixture::release(bytes);
    assert_eq!(
        release.publish_artifact(
            &mut Cursor::new(bytes),
            Path::new("invalid\0.zip"),
            &mut || 1500,
            &AtomicBool::new(false),
        ),
        Err(ArtifactError::Storage)
    );
}
