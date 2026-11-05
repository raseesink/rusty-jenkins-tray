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
