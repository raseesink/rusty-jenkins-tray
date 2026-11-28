use ed25519_dalek::{Signer, SigningKey};
use rusty_jenkins_tray::release::{SIGNING_PREFIX, Target, service::unix_now, verify_release};
use std::process::Command;

#[allow(dead_code)]
#[path = "support/package_fixture.rs"]
mod package_fixture;

fn invocation(version: &str) -> Command {
    let now = unix_now();
    let mut command = Command::new(env!("CARGO_BIN_EXE_release-manifest"));
    command.args([version, &(now - 1).to_string(), &(now + 3600).to_string()]);
    command
}

#[test]
fn exact_generated_bytes_verify_for_each_archive() {
    let dir = tempfile::tempdir().unwrap();
    let windows = package_fixture::zip(&package_fixture::windows());
    let mac = package_fixture::zip(&package_fixture::mac());
    let windows_path = dir.path().join("Windows portable.zip");
    let mac_path = dir.path().join("Mac development.zip");
    std::fs::write(&windows_path, &windows).unwrap();
    std::fs::write(&mac_path, &mac).unwrap();

    let output = invocation("1.0.0")
        .args([
            "x86_64-pc-windows-msvc",
            "https://release.example/windows.zip",
        ])
        .arg(&windows_path)
        .args(["aarch64-apple-darwin", "https://release.example/mac.zip"])
        .arg(&mac_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let key = SigningKey::from_bytes(&[41; 32]);
    let signature = key
        .sign(&[SIGNING_PREFIX, &output.stdout].concat())
        .to_bytes();
    for (target, archive, url) in [
        (
            Target::WindowsX64,
            windows,
            "https://release.example/windows.zip",
        ),
        (Target::MacArm64, mac, "https://release.example/mac.zip"),
    ] {
        let release = verify_release(
            &output.stdout,
            &signature,
            &key.verifying_key().to_bytes(),
            "0.9.0",
            target,
            unix_now(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(release.url().as_str(), url);
        assert_eq!(release.size(), archive.len() as u64);
        assert_eq!(
            release
                .sha256()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>(),
            package_fixture::hex(&archive)
        );
    }
}

#[test]
fn malformed_metadata_or_later_archive_emits_no_json() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private fixture.zip");
    std::fs::write(&path, package_fixture::zip(&package_fixture::windows())).unwrap();
    let args = [
        "x86_64-pc-windows-msvc",
        "https://release.example/windows.zip",
    ];
    for output in [
        invocation("1.1.0").args(args).arg(&path).output().unwrap(),
        invocation("1.0.0")
            .args(args)
            .arg(&path)
            .args(args)
            .arg(&path)
            .output()
            .unwrap(),
        invocation("1.0.0")
            .args(args)
            .arg(&path)
            .args(["aarch64-apple-darwin", "https://release.example/mac.zip"])
            .arg(&path)
            .output()
            .unwrap(),
        invocation("1.0.0")
            .args([args[0], "http://release.example/windows.zip"])
            .arg(&path)
            .output()
            .unwrap(),
    ] {
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            !error.is_empty()
                && !error.contains("private fixture")
                && !error.contains("release.example")
        );
    }
}
