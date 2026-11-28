use ed25519_dalek::{Signer, SigningKey};
use rusty_jenkins_tray::release::{MAX_MANIFEST_BYTES, MetadataError, SIGNING_PREFIX, manifest};
use std::{ffi::OsString, fs, io, process::Command};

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

#[test]
fn expiry_during_inspection_is_reported_as_freshness_failure() {
    let fixture = Fixture::new(1000, 2000);
    let mut calls = 0;
    let error = fixture
        .verify(&fixture.args, &mut || {
            calls += 1;
            if calls == 1 { 1500 } else { 2000 }
        })
        .unwrap_err();
    assert!(error.contains("not currently valid"), "{error}");
}

#[test]
fn non_unicode_version_and_public_key_fail_as_arguments() {
    #[cfg(unix)]
    let invalid: OsString = std::os::unix::ffi::OsStringExt::from_vec(vec![0xff]);
    #[cfg(windows)]
    let invalid: OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0xd800]);
    let fixture = Fixture::new(1000, 2000);
    for index in [1, 4] {
        let mut args = fixture.args.clone();
        args[index] = invalid.clone();
        let error = fixture.verify(&args, &mut || 1500).unwrap_err();
        assert!(error.starts_with("Usage:"), "{error}");
    }
}

#[test]
fn trusted_signature_cannot_bypass_metadata_or_zip_structure_checks() {
    let fixture = Fixture::new(1000, 2000);
    let bytes = fs::read(&fixture.args[2]).unwrap();
    let document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let key = SigningKey::from_bytes(&[41; 32]);
    let publish_fixture = |document: &serde_json::Value| {
        let bytes = serde_json::to_vec(document).unwrap();
        fs::write(&fixture.args[2], &bytes).unwrap();
        fs::write(
            &fixture.args[3],
            key.sign(&[SIGNING_PREFIX, &bytes].concat()).to_bytes(),
        )
        .unwrap();
    };

    let mut invalid_metadata = document.clone();
    invalid_metadata["artifacts"][1]["url"] = "http://private.example/windows.zip".into();
    publish_fixture(&invalid_metadata);
    assert!(
        fixture
            .verify(&fixture.args, &mut || 1500)
            .unwrap_err()
            .contains("invalid or ambiguous artifacts")
    );

    let invalid_zip = b"this is a signed payload without ZIP structure";
    let mut structurally_invalid = document;
    structurally_invalid["artifacts"][1]["size"] = invalid_zip.len().into();
    structurally_invalid["artifacts"][1]["sha256"] = package_fixture::hex(invalid_zip).into();
    fs::write(&fixture.args[6], invalid_zip).unwrap();
    publish_fixture(&structurally_invalid);
    assert!(
        fixture
            .verify(&fixture.args, &mut || 1500)
            .unwrap_err()
            .contains("A local archive could not be read")
    );
}

#[test]
fn signed_read_uses_a_stream_bound_even_if_a_file_grows() {
    for max in [64, usize::MAX] {
        assert!(matches!(
            manifest::read_signed_bytes(&mut io::repeat(0), 0, max, MetadataError::Size),
            Err(manifest::Error::Metadata(MetadataError::Size))
        ));
    }
}

#[test]
fn signed_read_hides_io_failures() {
    struct ReadFailure;
    impl io::Read for ReadFailure {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("private path"))
        }
    }
    let error =
        manifest::read_signed_bytes(&mut ReadFailure, 0, 64, MetadataError::Signature).unwrap_err();
    assert!(matches!(error, manifest::Error::SignedInput));
    assert!(!error.to_string().contains("private"));
}
