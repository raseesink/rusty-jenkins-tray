use rusty_jenkins_tray::desktop::instance::InstanceGuard;
use std::{fs, process::Command};

#[test]
fn public_activation_errors_are_fixed_and_redacted() {
    use rusty_jenkins_tray::desktop::DesktopError;
    assert!(DesktopError::AlreadyRunning.to_string().contains("tray"));
    assert!(DesktopError::Activation.to_string().contains("reopen"));
}

#[cfg(unix)]
#[test]
fn an_unwritable_mailbox_parent_rejects_submission_without_losing_ownership() {
    use std::os::unix::fs::PermissionsExt;
    struct Restore(std::path::PathBuf, fs::Permissions);
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, self.1.clone());
        }
    }
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let owner = InstanceGuard::acquire(&path).unwrap().unwrap();
    let _restore = Restore(
        root.path().to_owned(),
        fs::metadata(root.path()).unwrap().permissions(),
    );
    fs::set_permissions(root.path(), fs::Permissions::from_mode(0o500)).unwrap();
    assert!(InstanceGuard::request_open(&path).is_err());
    assert!(!owner.take_open_request().unwrap());
    assert!(InstanceGuard::acquire(&path).unwrap().is_none());
}

#[test]
fn reveal_request_child() {
    if let Some(path) = std::env::var_os("RJT_REVEAL_FIXTURE") {
        InstanceGuard::request_open(std::path::Path::new(&path)).unwrap();
    }
}

#[test]
fn cross_process_reveal_is_scoped_coalesced_and_never_reads_configuration() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let other = InstanceGuard::acquire(&root.path().join("other.json"))
        .unwrap()
        .unwrap();
    let owner = InstanceGuard::acquire(&path).unwrap().unwrap();
    fs::write(&path, "invalid private configuration must not be parsed").unwrap();
    for _ in 0..2 {
        assert!(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "reveal_request_child"])
                .env("RJT_REVEAL_FIXTURE", &path)
                .status()
                .unwrap()
                .success()
        );
    }
    assert!(!other.take_open_request().unwrap());
    assert!(owner.take_open_request().unwrap());
    assert!(!owner.take_open_request().unwrap());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "invalid private configuration must not be parsed"
    );
    drop(owner);
    assert!(InstanceGuard::request_open(&path).is_err());
    let next = InstanceGuard::acquire(&path).unwrap().unwrap();
    InstanceGuard::request_open(&path).unwrap();
    drop(next);
    let recovered = InstanceGuard::acquire(&path).unwrap().unwrap();
    assert!(recovered.take_open_request().unwrap());
}

#[test]
fn conflicts_are_preserved_and_activation_names_cannot_be_settings_targets() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let owner = InstanceGuard::acquire(&path).unwrap().unwrap();
    let marker = root.path().join("settings.json.instance.open");
    fs::write(&marker, "retained").unwrap();
    assert!(InstanceGuard::request_open(&path).is_err());
    assert!(owner.take_open_request().is_err());
    assert_eq!(fs::read_to_string(&marker).unwrap(), "retained");
    fs::remove_file(&marker).unwrap();
    fs::create_dir(&marker).unwrap();
    assert!(InstanceGuard::request_open(&path).is_err());
    assert!(owner.take_open_request().is_err());
    fs::remove_dir(&marker).unwrap();
    for name in ["settings.json.instance.open", "SETTINGS.INSTANCE.OPEN"] {
        assert!(InstanceGuard::acquire(&root.path().join(name)).is_err());
        assert!(InstanceGuard::request_open(&root.path().join(name)).is_err());
    }
    assert!(InstanceGuard::request_open(std::path::Path::new("")).is_err());
    #[cfg(unix)]
    {
        let retained = root.path().join("retained");
        fs::write(&retained, "private").unwrap();
        std::os::unix::fs::symlink(&retained, &marker).unwrap();
        assert!(InstanceGuard::request_open(&path).is_err());
        assert!(owner.take_open_request().is_err());
        assert_eq!(fs::read_to_string(&retained).unwrap(), "private");
    }
}
