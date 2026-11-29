use super::*;

#[cfg(windows)]
#[test]
fn windows_file_boundary_rejects_nonlocal_sound_and_unusable_system_root() {
    let unc = Path::new(r"\\example.invalid\share\sound.wav");
    assert_eq!(preview(unc), Err(SoundError::Path));
    let local = Path::new(r"C:\fixture\sound.wav");
    for root in [None, Some("relative".into())] {
        assert_eq!(play_windows(local, root), Err(SoundError::Playback));
    }
}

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
    assert_eq!(
        preview(&temp.path().join("missing-file.wav")),
        Err(SoundError::Playback)
    );
}

#[test]
fn player_reports_failed_launch_failed_exit_and_timeout() {
    let invalid = tempfile::tempdir().unwrap().path().join("missing-player");
    let timeout = Duration::from_secs(5);
    assert_eq!(run(Exec::cmd(invalid), timeout), Err(SoundError::Playback));
    assert_eq!(
        playback_result(Err(io::Error::other("private wait failure"))),
        Err(SoundError::Playback)
    );

    let executable = std::env::current_exe().unwrap();
    assert_eq!(run(Exec::cmd(&executable).arg("--list"), timeout), Ok(()));
    assert_eq!(
        run(Exec::cmd(&executable).arg("--invalid-flag"), timeout),
        Err(SoundError::Playback)
    );
    let started = std::time::Instant::now();
    assert_eq!(
        run(
            Exec::cmd(executable)
                .args(["--exact", "alerts::sound::tests::owned_child_wait_fixture"])
                .env("RJT_TEST_PREVIEW_WAIT", "1"),
            Duration::from_secs(1),
        ),
        Err(SoundError::Timeout)
    );
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn owned_child_wait_fixture() {
    if std::env::var_os("RJT_TEST_PREVIEW_WAIT").is_some() {
        std::thread::sleep(Duration::from_secs(30));
    }
}

#[test]
fn preview_errors_have_fixed_messages() {
    for (error, message) in [
        (SoundError::Path, "Choose an absolute path to a WAV file."),
        (
            SoundError::Playback,
            "Unable to play the WAV file. Check the file and try again.",
        ),
        (
            SoundError::Timeout,
            "WAV playback timed out. Try a shorter sound.",
        ),
    ] {
        assert_eq!(error.to_string(), message);
    }
}
