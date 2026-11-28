#[cfg(target_os = "macos")]
#[test]
fn unbundled_native_adapter_fails_without_prompting_or_sending() {
    use rusty_jenkins_tray::{
        alerts::{AlertBackend, AlertError, AlertMessage, native::NativeAlerts},
        bundle,
    };
    assert_eq!(bundle::application_identifier(), None);
    let mut backend = NativeAlerts::default();
    assert_eq!(backend.permission(false), Err(AlertError::Native));
    assert_eq!(backend.permission(true), Err(AlertError::Native));
    for sound in [false, true] {
        assert_eq!(
            backend.send(&AlertMessage::test(sound)),
            Err(AlertError::Native)
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires macOS signing; queries permission in an isolated app bundle without prompting"]
fn signed_bundle_permission_query() {
    use rusty_jenkins_tray::{
        alerts::{AlertBackend, native::NativeAlerts},
        bundle,
    };
    if let Some(path) = std::env::var_os("RJT_ALERT_QUERY_RESULT") {
        assert_eq!(
            bundle::application_identifier().as_deref(),
            Some(bundle::APP_ID)
        );
        let result = NativeAlerts::default().permission(false);
        std::fs::write(path, format!("{result:?}")).unwrap();
        assert!(
            result.is_ok(),
            "query-only native permission check failed: {result:?}"
        );
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let app = directory.path().join("AlertQuery.app");
    let result = directory.path().join("permission.txt");
    bundle::package(&std::env::current_exe().unwrap(), &app).unwrap();
    let output =
        std::process::Command::new(app.join("Contents/MacOS").join(bundle::APP_EXECUTABLE))
            .args([
                "--ignored",
                "--exact",
                "signed_bundle_permission_query",
                "--nocapture",
            ])
            .env("RJT_ALERT_QUERY_RESULT", &result)
            .output()
            .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(std::fs::read_to_string(result).unwrap().starts_with("Ok("));
}

#[test]
#[ignore = "requires a native audio session; plays a short generated silence"]
fn native_preview_plays_a_literal_wav_path() {
    use rusty_jenkins_tray::alerts::{
        AlertError, AlertService, Permission, SoundError, native::NativeAlerts,
    };
    use std::time::{Duration, Instant};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Preview ['&] space.WAV");
    let header = b"RIFF\x44\x03\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x20\x03\0\0";
    let mut wave = header.to_vec();
    wave.resize(header.len() + 800, 0);
    std::fs::write(&path, wave).unwrap();

    let mut service = AlertService::spawn(Box::<NativeAlerts>::default());
    service.preview(path.clone()).unwrap();
    assert_eq!(service.preview(path.clone()), Err(AlertError::Busy));
    assert_eq!(service.allow(), Err(AlertError::Busy));
    let wait = |service: &mut AlertService| {
        let deadline = Instant::now() + Duration::from_secs(8);
        while service.management_pending() {
            assert!(Instant::now() < deadline);
            service.poll();
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    wait(&mut service);
    assert_eq!(service.preview_result, Some(Ok(())));
    assert_eq!(service.permission, Permission::Unknown);
    service.submit_sound("relative.wav".into()).unwrap();
    service.preview(path.clone()).unwrap();
    wait(&mut service);
    assert_eq!(service.sound_error, Some(SoundError::Path));

    service.submit_sound(path.clone()).unwrap();
    service.preview(path.clone()).unwrap();
    wait(&mut service);
    assert_eq!(service.sound_error, None);
    assert_eq!(service.permission, Permission::Unknown);

    std::fs::remove_file(&path).unwrap();
    service.preview(path).unwrap();
    wait(&mut service);
    assert_eq!(service.preview_result, Some(Err(SoundError::Playback)));
    assert_eq!(
        SoundError::Playback.to_string(),
        "Unable to play the WAV file. Check the file and try again."
    );
}
