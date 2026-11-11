use super::*;

#[test]
fn filesystem_failures_never_turn_into_reveal_success() {
    struct Faults {
        operation: u8,
        kind: io::ErrorKind,
    }
    impl Signals for Faults {
        fn create(&mut self, path: &Path) -> io::Result<()> {
            if self.operation == 0 {
                Err(io::Error::from(self.kind))
            } else {
                NativeSignals.create(path)
            }
        }
        fn metadata(&mut self, path: &Path) -> io::Result<fs::Metadata> {
            if self.operation == 1 {
                Err(io::Error::from(self.kind))
            } else {
                NativeSignals.metadata(path)
            }
        }
        fn remove(&mut self, _: &Path) -> io::Result<()> {
            Err(io::Error::from(self.kind))
        }
    }
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("marker");
    assert!(
        submit(
            &path,
            &mut Faults {
                operation: 0,
                kind: io::ErrorKind::PermissionDenied
            }
        )
        .is_err()
    );
    assert!(
        take(
            &path,
            &mut Faults {
                operation: 1,
                kind: io::ErrorKind::PermissionDenied
            }
        )
        .is_err()
    );
    fs::write(&path, []).unwrap();
    assert!(
        submit(
            &path,
            &mut Faults {
                operation: 1,
                kind: io::ErrorKind::PermissionDenied
            }
        )
        .is_err()
    );
    assert!(
        take(
            &path,
            &mut Faults {
                operation: 2,
                kind: io::ErrorKind::PermissionDenied
            }
        )
        .is_err()
    );
    assert!(
        !take(
            &path,
            &mut Faults {
                operation: 2,
                kind: io::ErrorKind::NotFound
            }
        )
        .unwrap()
    );
    assert!(path.is_file());
}

#[cfg(unix)]
#[test]
fn equivalent_settings_alias_queues_to_the_owned_target() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    fs::write(&path, "unchanged").unwrap();
    let alias = root.path().join("alias.json");
    std::os::unix::fs::symlink(&path, &alias).unwrap();
    let owner = InstanceGuard::acquire(&path).unwrap().unwrap();
    InstanceGuard::request_open(&alias).unwrap();
    InstanceGuard::request_open(&alias).unwrap();
    assert!(owner.take_open_request().unwrap());
    assert!(!owner.take_open_request().unwrap());
    assert!(!marker(&alias).exists());
}

#[test]
fn invalid_settings_resolution_cannot_queue_an_open_request() {
    let root = tempfile::tempdir().unwrap();
    assert!(InstanceGuard::request_open(&root.path().join("absent-parent/../invalid")).is_err());
}
