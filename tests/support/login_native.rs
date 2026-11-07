use super::*;
#[cfg(target_os = "macos")]
#[test]
fn generated_launchagent_is_accepted_by_the_native_plist_parser() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("fixture.plist");
    let target = Target::new(
        Platform::Mac,
        "/Applications/CI & Tray.app/Contents/MacOS/rusty-jenkins-tray",
        "/Users/fixture/配置 & settings.json",
    )
    .unwrap();
    std::fs::write(&path, target.payload()).unwrap();
    let output = std::process::Command::new("/usr/bin/plutil")
        .args(["-convert", "json", "-o", "-"])
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success());
    let plist: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plist["Label"], LABEL);
    assert_eq!(plist["RunAtLoad"], true);
    assert_eq!(plist["LimitLoadToSessionType"], "Aqua");
    assert!(plist.get("KeepAlive").is_none());
    assert_eq!(
        plist["ProgramArguments"],
        serde_json::json!([
            target.executable(),
            "--background",
            "--require-bundle",
            "--config",
            target.configuration()
        ])
    );
}
#[cfg(target_os = "macos")]
#[test]
fn native_context_is_captured_without_registration_and_invalid_bundles_are_unavailable() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("settings.json");
    let home = directory.path().join("home");
    let exe = PathBuf::from("/Applications/Rusty.app/Contents/MacOS/rusty-jenkins-tray");
    for (e, c, d, h, id) in [
        (
            None,
            Some(config.as_path()),
            Some(directory.path()),
            Some(home.as_path()),
            Some(crate::bundle::APP_ID),
        ),
        (
            Some(exe.clone()),
            None,
            Some(directory.path()),
            Some(home.as_path()),
            Some(crate::bundle::APP_ID),
        ),
        (
            Some(exe.clone()),
            Some(config.as_path()),
            None,
            Some(home.as_path()),
            Some(crate::bundle::APP_ID),
        ),
        (
            Some(exe.clone()),
            Some(config.as_path()),
            Some(directory.path()),
            None,
            Some(crate::bundle::APP_ID),
        ),
        (
            Some(exe.clone()),
            Some(config.as_path()),
            Some(directory.path()),
            Some(home.as_path()),
            None,
        ),
    ] {
        assert!(build(e, c, d, h, id).is_err());
    }
    for path in [
        "/tmp/tray",
        "/A.app/Contents/MacOS/other",
        "/A.app/Contents/Other/rusty-jenkins-tray",
        "/A.app/Other/MacOS/rusty-jenkins-tray",
        "/A/Contents/MacOS/rusty-jenkins-tray",
    ] {
        assert!(matches!(
            build(
                Some(path.into()),
                Some(&config),
                Some(directory.path()),
                Some(&home),
                Some(crate::bundle::APP_ID)
            ),
            Err(Error::Unavailable)
        ));
    }
    assert!(
        build(
            Some("/A\n.app/Contents/MacOS/rusty-jenkins-tray".into()),
            Some(&config),
            Some(directory.path()),
            Some(&home),
            Some(crate::bundle::APP_ID)
        )
        .is_err()
    );
    let s = build(
        Some(exe),
        Some(&config),
        Some(directory.path()),
        Some(&home),
        Some(crate::bundle::APP_ID),
    )
    .unwrap();
    assert_eq!(s.status, crate::login::Status::Unknown);
    assert!(!home.exists());
    assert!(service(Some(&config), Some(directory.path())).is_err());
}
#[cfg(target_os = "windows")]
#[test]
fn windows_context_captures_target_without_touching_run_entry() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("settings.json");
    assert!(
        build(
            Some("relative.exe".into()),
            Some(&config),
            Some(directory.path()),
            None,
            None
        )
        .is_err()
    );
    assert!(build(None, Some(&config), Some(directory.path()), None, None).is_err());
    assert!(
        build(
            std::env::current_exe().ok(),
            None,
            Some(directory.path()),
            None,
            None
        )
        .is_err()
    );
    assert!(
        build(
            std::env::current_exe().ok(),
            Some(&config),
            None,
            None,
            None
        )
        .is_err()
    );
    assert_eq!(
        service(Some(&config), Some(directory.path()))
            .unwrap()
            .status,
        crate::login::Status::Unknown
    );
}
