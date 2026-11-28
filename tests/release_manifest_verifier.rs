use ed25519_dalek::{Signer, SigningKey};
use rusty_jenkins_tray::release::{MAX_MANIFEST_BYTES, SIGNING_PREFIX, manifest};
use std::{ffi::OsString, fs, process::Command};

#[allow(dead_code)]
#[path = "support/package_fixture.rs"]
mod package_fixture;

struct Fixture {
    directory: tempfile::TempDir,
    args: Vec<OsString>,
}

impl Fixture {
    fn new(published: u64, expires: u64) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let mac = directory.path().join("private mac.zip");
        let windows = directory.path().join("private windows.zip");
        fs::write(&mac, package_fixture::zip(&package_fixture::mac())).unwrap();
        fs::write(&windows, package_fixture::zip(&package_fixture::windows())).unwrap();

        let mut bytes = Vec::new();
        manifest::cli(
            &[
                "1.0.0".into(),
                published.to_string().into(),
                expires.to_string().into(),
                "aarch64-apple-darwin".into(),
                "https://private.example/mac.zip".into(),
                mac.clone().into(),
                "x86_64-pc-windows-msvc".into(),
                "https://private.example/windows.zip".into(),
                windows.clone().into(),
            ],
            &mut bytes,
            &mut || published,
        )
        .unwrap();

        let json = directory.path().join("private manifest.json");
        let signature = directory.path().join("private manifest.sig");
        let key = SigningKey::from_bytes(&[41; 32]);
        fs::write(&json, &bytes).unwrap();
        fs::write(
            &signature,
            key.sign(&[SIGNING_PREFIX, &bytes].concat()).to_bytes(),
        )
        .unwrap();
        let public_key: String = key
            .verifying_key()
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let args = vec![
            "--verify".into(),
            "1.0.0".into(),
            json.into(),
            signature.into(),
            public_key.into(),
            "x86_64-pc-windows-msvc".into(),
            windows.into(),
            "aarch64-apple-darwin".into(),
            mac.into(),
        ];
        Self { directory, args }
    }

    fn verify(&self, args: &[OsString], now: &mut dyn FnMut() -> u64) -> Result<(), String> {
        let mut output = Vec::new();
        let result = manifest::cli(args, &mut output, now).map_err(|error| error.to_string());
        assert!(output.is_empty());
        result
    }

    fn fails(&self, args: &[OsString]) {
        let error = self.verify(args, &mut || 1500).unwrap_err();
        assert!(!error.contains("private"));
        assert!(!error.contains(&self.args[4].to_string_lossy().to_string()));
    }
}

#[test]
fn command_checks_the_complete_set_without_mutating_inputs() {
    let now = rusty_jenkins_tray::release::service::unix_now();
    let fixture = Fixture::new(now, now + 600);
    let paths = [2, 3, 6, 8].map(|index| &fixture.args[index]);
    let before = paths.map(|path| fs::read(path).unwrap());
    let output = Command::new(env!("CARGO_BIN_EXE_release-manifest"))
        .args(&fixture.args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    assert_eq!(paths.map(|path| fs::read(path).unwrap()), before);
}

#[test]
fn mismatched_target_version_key_and_files_fail_closed() {
    let fixture = Fixture::new(1000, 2000);
    assert!(fixture.verify(&fixture.args, &mut || 1500).is_ok());
    for (index, replacement) in [
        (1, "1.1.0"),
        (1, "1.0.0-dev"),
        (4, "invalid"),
        (5, "unknown"),
        (7, "x86_64-pc-windows-msvc"),
        (7, "x86_64-apple-darwin"),
    ] {
        let mut args = fixture.args.clone();
        args[index] = replacement.into();
        fixture.fails(&args);
    }
    for end in [1, 5, 7, 8] {
        fixture.fails(&fixture.args[..end]);
    }
    let mut extra = fixture.args.clone();
    extra.extend(["x86_64-apple-darwin".into(), fixture.args[8].clone()]);
    fixture.fails(&extra);
    let mut wrong_key = fixture.args.clone();
    wrong_key[4] = "00".repeat(32).into();
    fixture.fails(&wrong_key);

    let mut args = fixture.args.clone();
    for index in [2, 3, 6] {
        args[index] = fixture.directory.path().join("missing private file").into();
        fixture.fails(&args);
        args[index] = fixture.args[index].clone();
    }

    for (index, replacement) in [
        (2, b" ".to_vec()),
        (2, vec![0; MAX_MANIFEST_BYTES + 1]),
        (3, vec![0; 64]),
        (3, vec![0; 65]),
        (3, vec![0; 63]),
        (6, b"modified archive".to_vec()),
    ] {
        let path = &fixture.args[index];
        let original = fs::read(path).unwrap();
        fs::write(path, replacement).unwrap();
        fixture.fails(&fixture.args);
        fs::write(path, original).unwrap();
    }
}

#[test]
fn expiry_is_rechecked_after_every_archive_has_been_inspected() {
    let fixture = Fixture::new(1000, 2000);
    assert!(fixture.verify(&fixture.args, &mut || 2000).is_err());
    let mut calls = 0;
    fixture
        .verify(&fixture.args, &mut || {
            calls += 1;
            1500
        })
        .unwrap();
    let mut current = 0;
    let error = fixture
        .verify(&fixture.args, &mut || {
            current += 1;
            if current == calls { 2000 } else { 1500 }
        })
        .unwrap_err();
    assert!(error.contains("not currently valid"));
}
