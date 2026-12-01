use rusty_jenkins_tray::diagnostics::startup::{Lifecycle, StartupJournal};
use std::fs;

#[test]
fn restart_retains_only_fixed_lifecycle_evidence_and_detects_incomplete_sessions() {
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("private-settings.json");
    let file = dir.path().join("private-settings.json.startup-journal");
    let mut first = StartupJournal::start(&settings).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "startup\n");
    first.record(Lifecycle::Ready).unwrap();
    drop(first); // models abrupt termination without a completion event
    let mut second = StartupJournal::start(&settings).unwrap();
    second.record(Lifecycle::Failed).unwrap();
    let mut third = StartupJournal::start(&settings).unwrap();
    third.record(Lifecycle::Ready).unwrap();
    third.record(Lifecycle::Completed).unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        concat!(
            "startup\nready\nprevious session incomplete\nstartup\nfailed\n",
            "startup\nready\ncompleted\n"
        )
    );
    drop(third);
    let _fourth = StartupJournal::start(&settings).unwrap();
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .ends_with("completed\nstartup\n")
    );
}

#[test]
fn restart_preserves_runtime_failure_as_incomplete_history() {
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("settings.json");
    let path = dir.path().join("settings.json.startup-journal");
    for failure in ["worker failed", "tray failed", "monitoring read failed"] {
        let history = format!("startup\nready\n{failure}\n");
        fs::write(&path, &history).unwrap();
        let _restarted = StartupJournal::start(&settings).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("{history}previous session incomplete\nstartup\n")
        );
    }
}

#[test]
fn restart_with_monitoring_failure_retains_the_latest_64_categories() {
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("settings.json");
    let path = dir.path().join("settings.json.startup-journal");
    let history = "startup\nready\n".repeat(31) + "ready\nmonitoring read failed\n";
    fs::write(&path, &history).unwrap();
    let mut restarted = StartupJournal::start(&settings).unwrap();
    restarted.record(Lifecycle::Completed).unwrap();
    let updated = fs::read_to_string(path).unwrap();
    assert_eq!(updated.lines().count(), 64);
    assert_eq!(
        updated.lines().take(61).collect::<Vec<_>>(),
        history.lines().skip(3).collect::<Vec<_>>()
    );
    assert!(updated.ends_with("previous session incomplete\nstartup\ncompleted\n"));
}

#[test]
fn an_unwritable_diagnostic_stream_preserves_the_launch_exit_result() {
    use std::process::{Command, Stdio};

    let directory = tempfile::tempdir().unwrap();
    let settings = directory.path().join("settings.json");
    fs::write(&settings, "invalid settings").unwrap();
    fs::create_dir(directory.path().join("settings.json.startup-journal")).unwrap();
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_rusty-jenkins-tray"))
        .arg("--config")
        .arg(&settings)
        .stderr(Stdio::from(writer))
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1));
    assert_eq!(fs::read_to_string(settings).unwrap(), "invalid settings");
}

#[test]
fn corrupt_oversized_or_excessive_input_resets_without_copying_private_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("settings");
    let file = dir.path().join("settings.startup-journal");
    for invalid in [
        b"private https://controller/token\n".to_vec(),
        b"monitoring read failed: HTTP 401 from https://controller/private\n".to_vec(),
        vec![0xff],
        vec![b'x'; 4097],
        b"startup".to_vec(),
        b"startup\r\n".to_vec(),
        b"\n".to_vec(),
        b"startup\n".repeat(65),
    ] {
        fs::write(&file, invalid).unwrap();
        let _journal = StartupJournal::start(&settings).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "history reset\nstartup\n"
        );
        let _reopened = StartupJournal::start(&settings).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "history reset\nstartup\nprevious session incomplete\nstartup\n"
        );
    }
    fs::write(&file, "").unwrap();
    let mut journal = StartupJournal::start(&settings).unwrap();
    for _ in 0..100 {
        journal.record(Lifecycle::Ready).unwrap();
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), "ready\n".repeat(64));
    drop(journal);
    let _journal = StartupJournal::start(&settings).unwrap();
    let content = fs::read_to_string(&file).unwrap();
    assert_eq!(content.lines().count(), 64);
    assert!(content.ends_with("ready\nprevious session incomplete\nstartup\n"));
}

#[test]
fn rejects_nonregular_targets_and_propagates_storage_failures() {
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("settings");
    let file = dir.path().join("settings.startup-journal");
    fs::create_dir(&file).unwrap();
    assert!(StartupJournal::start(&settings).is_err());
    fs::remove_dir(&file).unwrap();
    let mut journal = StartupJournal::start(&settings).unwrap();
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    assert!(journal.record(Lifecycle::Completed).is_err());
    assert!(StartupJournal::start(&dir.path().join("missing/settings")).is_err());
    assert!(StartupJournal::start(std::path::Path::new("/")).is_err());
    let parent_file = dir.path().join("file");
    fs::write(&parent_file, "not a directory").unwrap();
    assert!(StartupJournal::start(&parent_file.join("settings")).is_err());
}

#[cfg(unix)]
#[test]
fn symlink_destination_is_never_read_or_modified() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("private");
    fs::write(&target, "private token").unwrap();
    std::os::unix::fs::symlink(&target, dir.path().join("settings.startup-journal")).unwrap();
    assert!(StartupJournal::start(&dir.path().join("settings")).is_err());
    assert_eq!(fs::read_to_string(target).unwrap(), "private token");
}

#[test]
fn failed_open_and_read_leave_existing_evidence_unchanged() {
    use std::io::{self, Read};
    struct FailedRead;
    impl Read for FailedRead {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("private read error"))
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let settings = directory.path().join("settings");
    let journal = directory.path().join("settings.startup-journal");
    fs::write(&journal, "startup\nready\n").unwrap();
    assert!(
        StartupJournal::start_with(&settings, &mut |_| {
            Err(io::Error::other("private open error"))
        })
        .is_err()
    );
    assert!(StartupJournal::start_with(&settings, &mut |_| Ok(Box::new(FailedRead))).is_err());
    assert_eq!(fs::read_to_string(journal).unwrap(), "startup\nready\n");
}
