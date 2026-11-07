use rusty_jenkins_tray::desktop::instance::{InstanceError, InstanceGuard};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
};

#[test]
fn ownership_is_nonblocking_independent_and_does_not_write_settings_or_truncate_artifacts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested/settings.json");
    let guard = InstanceGuard::acquire(&path).unwrap().unwrap();
    assert!(!path.exists());
    assert_eq!(
        guard.configuration_path(),
        fs::canonicalize(path.parent().unwrap())
            .unwrap()
            .join("settings.json")
    );
    assert!(InstanceGuard::acquire(&path).unwrap().is_none());
    let other = InstanceGuard::acquire(&dir.path().join("nested/other.json"))
        .unwrap()
        .unwrap();
    let artifact = path.with_file_name("settings.json.instance.lock");
    assert!(artifact.is_file());
    drop(guard);
    fs::write(&artifact, b"not a PID; preserve this marker").unwrap();
    let guard = InstanceGuard::acquire(&path).unwrap().unwrap();
    // Windows byte-range locks prevent reads until ownership is released.
    drop(guard);
    assert_eq!(
        fs::read(&artifact).unwrap(),
        b"not a PID; preserve this marker"
    );
    assert!(artifact.exists());
    assert!(InstanceGuard::acquire(&path).unwrap().is_some());
    drop(other);
}
#[test]
fn normalized_paths_and_existing_settings_preserve_identity_and_bytes() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let path = dir.path().join("settings.json");
    fs::write(&path, b"untouched configuration").unwrap();
    let guard = InstanceGuard::acquire(&path).unwrap().unwrap();
    let relative = path.strip_prefix(std::env::current_dir().unwrap()).unwrap();
    assert!(InstanceGuard::acquire(relative).unwrap().is_none());
    assert!(
        InstanceGuard::acquire(&dir.path().join("./settings.json"))
            .unwrap()
            .is_none()
    );
    assert_eq!(fs::read(&path).unwrap(), b"untouched configuration");
    drop(guard);
}
#[cfg(unix)]
#[test]
fn symbolic_aliases_contend_and_dangling_config_or_nonregular_lock_files_fail() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    fs::write(&path, b"fixture").unwrap();
    let alias = dir.path().join("alias.json");
    symlink(&path, &alias).unwrap();
    let directory_alias = dir.path().join("linked");
    symlink(dir.path(), &directory_alias).unwrap();
    let guard = InstanceGuard::acquire(&path).unwrap().unwrap();
    assert!(InstanceGuard::acquire(&alias).unwrap().is_none());
    assert!(
        InstanceGuard::acquire(&directory_alias.join("settings.json"))
            .unwrap()
            .is_none()
    );
    drop(guard);
    fs::remove_file(&path).unwrap();
    assert!(matches!(InstanceGuard::acquire(&alias), Err(InstanceError)));
    let target = dir.path().join("must-not-touch");
    fs::write(&target, b"protected").unwrap();
    let artifact = path.with_file_name("settings.json.instance.lock");
    fs::remove_file(&artifact).unwrap();
    symlink(&target, &artifact).unwrap();
    assert!(matches!(InstanceGuard::acquire(&path), Err(InstanceError)));
    assert_eq!(fs::read(&target).unwrap(), b"protected");
}
#[test]
fn storage_failures_are_redacted_and_never_start_unlocked() {
    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("private-secret");
    fs::write(&parent, b"not a directory").unwrap();
    assert!(matches!(
        InstanceGuard::acquire(&parent.join("settings.json")),
        Err(InstanceError)
    ));
    let artifact = dir.path().join("settings.json.instance.lock");
    fs::create_dir(&artifact).unwrap();
    assert!(matches!(
        InstanceGuard::acquire(&dir.path().join("settings.json")),
        Err(InstanceError)
    ));
    assert!(!format!("{InstanceError:?} {InstanceError}").contains("secret"));
}
// The parent invokes only this test with a temporary settings target. No OS login locations are used.
#[test]
fn child_process_holds_real_ownership_until_killed() {
    let Some(path) = std::env::var_os("RUSTY_INSTANCE_FIXTURE") else {
        return;
    };
    let _guard = InstanceGuard::acquire(&PathBuf::from(path))
        .unwrap()
        .unwrap();
    println!("INSTANCE_READY");
    std::io::stdout().flush().unwrap();
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
}
#[test]
fn process_contention_and_abrupt_exit_recover_without_marker_removal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_process_holds_real_ownership_until_killed",
            "--nocapture",
        ])
        .env("RUSTY_INSTANCE_FIXTURE", &path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut ready = String::new();
    while !ready.contains("INSTANCE_READY") {
        assert_ne!(reader.read_line(&mut ready).unwrap(), 0);
    }
    assert!(InstanceGuard::acquire(&path).unwrap().is_none());
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(path.with_file_name("settings.json.instance.lock").is_file());
    assert!(InstanceGuard::acquire(&path).unwrap().is_some());
}

#[test]
fn duplicate_executable_exits_before_parsing_configuration_or_opening_native_services() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    fs::write(&path, b"invalid secret configuration").unwrap();
    let _guard = InstanceGuard::acquire(&path).unwrap().unwrap();
    for background in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"));
        command.arg("--config").arg(&path);
        if background {
            command.arg("--background");
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.success(), background);
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!error.contains("secret"));
        if background {
            assert!(error.is_empty());
        } else {
            assert!(error.contains("already running") && error.contains("tray"));
        }
    }
    assert_eq!(fs::read(&path).unwrap(), b"invalid secret configuration");
    let blocked = directory.path().join("blocked.json");
    fs::create_dir(blocked.with_file_name("blocked.json.instance.lock")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .arg("--config")
        .arg(&blocked)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("ownership")
    );
}

#[test]
fn invalid_and_overlong_target_names_fail_explicitly() {
    assert!(matches!(
        InstanceGuard::acquire(std::path::Path::new("")),
        Err(InstanceError)
    ));
    let directory = tempfile::tempdir().unwrap();
    for length in [250, 300] {
        assert!(matches!(
            InstanceGuard::acquire(&directory.path().join("x".repeat(length))),
            Err(InstanceError)
        ));
    }
}

#[test]
fn roots_and_unwritable_artifacts_fail_without_configuration_changes() {
    let directory = tempfile::tempdir().unwrap();
    let root = std::env::current_dir()
        .unwrap()
        .ancestors()
        .last()
        .unwrap()
        .to_owned();
    assert!(matches!(InstanceGuard::acquire(&root), Err(InstanceError)));
    assert!(matches!(
        InstanceGuard::acquire(&directory.path().join("..")),
        Err(InstanceError)
    ));
    let path = directory.path().join("settings.json");
    let artifact = path.with_file_name("settings.json.instance.lock");
    fs::write(&artifact, b"retained").unwrap();
    let original = fs::metadata(&artifact).unwrap().permissions();
    let mut readonly = original.clone();
    readonly.set_readonly(true);
    fs::set_permissions(&artifact, readonly).unwrap();
    let result = InstanceGuard::acquire(&path);
    fs::set_permissions(&artifact, original).unwrap();
    assert!(matches!(result, Err(InstanceError)));
    assert_eq!(fs::read(&artifact).unwrap(), b"retained");
    assert!(!path.exists());
    #[cfg(unix)]
    {
        let alias = directory.path().join("root-link");
        std::os::unix::fs::symlink(&root, &alias).unwrap();
        assert!(matches!(InstanceGuard::acquire(&alias), Err(InstanceError)));
    }
}

#[test]
fn ownership_artifacts_cannot_be_configuration_targets_of_another_session() {
    use rusty_jenkins_tray::config::ConfigStore;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let artifact = path.with_file_name("settings.json.instance.lock");
    // A settings writer targeting this path would replace the inode locked by the first session.
    let mut store = ConfigStore::open(&artifact).unwrap();
    store
        .update(|configuration| configuration.set_refresh_interval_seconds(20))
        .unwrap();
    let _owner = InstanceGuard::acquire(&path).unwrap().unwrap();
    assert!(
        matches!(InstanceGuard::acquire(&artifact), Err(InstanceError)),
        "ownership artifacts must not admit a second configuration writer"
    );
    assert!(InstanceGuard::acquire(&path).unwrap().is_none());
    assert!(matches!(
        InstanceGuard::acquire(&directory.path().join("another.INSTANCE.LOCK")),
        Err(InstanceError)
    ));
    #[cfg(unix)]
    {
        let alias = directory.path().join("alias.json");
        std::os::unix::fs::symlink(&artifact, &alias).unwrap();
        assert!(matches!(InstanceGuard::acquire(&alias), Err(InstanceError)));
    }
}

#[test]
fn bundle_requirement_is_checked_before_duplicate_exit_or_ownership_creation() {
    for occupied in [true, false] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        let _owner = occupied.then(|| InstanceGuard::acquire(&path).unwrap().unwrap());
        let output = Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
            .args(["--background", "--require-bundle", "--config"])
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            !output.status.success(),
            "an unbundled duplicate must still fail its bundle requirement"
        );
        assert!(String::from_utf8(output.stderr).unwrap().contains("bundle"));
        assert_eq!(
            path.with_file_name("settings.json.instance.lock").exists(),
            occupied
        );
        assert!(!path.exists());
    }
}

#[test]
fn startup_journal_names_and_resolved_aliases_are_reserved_before_settings_access() {
    let directory = tempfile::tempdir().unwrap();
    for name in ["settings.json.startup-journal", "other.STARTUP-JOURNAL"] {
        let artifact = directory.path().join(name);
        fs::write(&artifact, "startup\nready\n").unwrap();
        assert!(matches!(
            InstanceGuard::acquire(&artifact),
            Err(InstanceError)
        ));
        assert_eq!(fs::read_to_string(&artifact).unwrap(), "startup\nready\n");
    }
    #[cfg(unix)]
    {
        let alias = directory.path().join("alias.json");
        std::os::unix::fs::symlink(
            directory.path().join("settings.json.startup-journal"),
            &alias,
        )
        .unwrap();
        assert!(matches!(InstanceGuard::acquire(&alias), Err(InstanceError)));
    }
}
