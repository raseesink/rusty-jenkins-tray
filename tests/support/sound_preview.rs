use super::*;

#[test]
fn preview_rejects_relative_paths_and_non_wav_extensions() {
    let temp = tempfile::tempdir().unwrap();
    for path in [
        Path::new("relative.wav").to_owned(),
        temp.path().join("sound.mp3"),
        temp.path().join("no-extension"),
    ] {
        assert_eq!(preview(&path), Err(SoundError::Path));
    }
}

#[test]
fn player_reports_failed_launch_failed_exit_and_timeout() {
    let invalid = tempfile::tempdir().unwrap().path().join("missing-player");
    let timeout = Duration::from_secs(5);
    assert_eq!(run(Exec::cmd(invalid), timeout), Err(SoundError::Playback));
    let executable = std::env::current_exe().unwrap();
    assert_eq!(
        run(Exec::cmd(&executable).arg("--invalid-flag"), timeout),
        Err(SoundError::Playback)
    );
    assert_eq!(
        run(
            Exec::cmd(executable)
                .args(["--exact", "alerts::sound::tests::owned_child_wait_fixture"])
                .env("RJT_TEST_PREVIEW_WAIT", "1"),
            Duration::from_secs(1),
        ),
        Err(SoundError::Timeout)
    );
    assert_eq!(
        SoundError::Timeout.to_string(),
        "WAV preview timed out. Try a shorter sound."
    );
}

#[test]
fn owned_child_wait_fixture() {
    if std::env::var_os("RJT_TEST_PREVIEW_WAIT").is_some() {
        std::thread::sleep(Duration::from_secs(30));
    }
}
