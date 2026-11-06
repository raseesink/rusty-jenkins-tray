use ed25519_dalek::{Signer, SigningKey};
use rusty_jenkins_tray::release::{MetadataError as E, Target, VerifiedRelease, verify_release};
use serde_json::{Value, json};

const PREFIX: &[u8] = b"RustyJenkinsTray release manifest v1\n";
const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn documented_example_is_valid_when_authenticated_at_its_fixture_time() {
    let bytes = include_bytes!("../docs/release-manifest.example.json");
    let (key, signature) = signed(bytes);
    let release = verify_release(bytes, &signature, &key, "1.9.0", Target::WindowsX64, 1500)
        .unwrap()
        .unwrap();
    assert_eq!(release.size(), 34567);
    assert_eq!(release.expires_at(), 2000);
}

fn fixture() -> Value {
    json!({
        "schema": 1, "application_id": "org.rustyjenkinstray.app", "channel": "stable",
        "version": "1.10.0", "published_unix_seconds": 1000, "expires_unix_seconds": 2000,
        "artifacts": [
            {"target": "aarch64-apple-darwin", "format": "macos-app-zip", "url": "https://releases.example/mac-arm.zip", "size": 12345, "sha256": HASH},
            {"target": "x86_64-apple-darwin", "format": "macos-app-zip", "url": "https://releases.example/mac-intel.zip", "size": 23456, "sha256": HASH},
            {"target": "x86_64-pc-windows-msvc", "format": "windows-portable-zip", "url": "https://releases.example/windows.zip", "size": 34567, "sha256": HASH}
        ]
    })
}

fn signed(bytes: &[u8]) -> ([u8; 32], [u8; 64]) {
    let key = SigningKey::from_bytes(&[7; 32]); // fixture-only key; never a publisher key
    let message = [PREFIX, bytes].concat();
    (
        key.verifying_key().to_bytes(),
        key.sign(&message).to_bytes(),
    )
}

fn check(
    value: &Value,
    current: &str,
    target: Target,
    now: u64,
) -> Result<Option<VerifiedRelease>, E> {
    let bytes = serde_json::to_vec(value).unwrap();
    let (key, signature) = signed(&bytes);
    verify_release(&bytes, &signature, &key, current, target, now)
}

fn rejects(value: &Value, expected: E) {
    assert_eq!(
        check(value, "1.0.0", Target::MacArm64, 1500).unwrap_err(),
        expected
    );
}

#[test]
fn authentic_release_selects_exact_supported_target_identity() {
    for (target, url, size) in [
        (
            Target::MacArm64,
            "https://releases.example/mac-arm.zip",
            12345,
        ),
        (
            Target::MacX64,
            "https://releases.example/mac-intel.zip",
            23456,
        ),
        (
            Target::WindowsX64,
            "https://releases.example/windows.zip",
            34567,
        ),
    ] {
        let release = check(&fixture(), "1.9.0", target, 1500).unwrap().unwrap();
        assert_eq!(release.version().to_string(), "1.10.0");
        assert_eq!(release.target(), target);
        assert_eq!(release.url().as_str(), url);
        assert_eq!(release.size(), size);
        assert_eq!(release.expires_at(), 2000);
        assert_eq!(
            *release.sha256(),
            [
                1, 35, 69, 103, 137, 171, 205, 239, 1, 35, 69, 103, 137, 171, 205, 239, 1, 35, 69,
                103, 137, 171, 205, 239, 1, 35, 69, 103, 137, 171, 205, 239
            ]
        );
    }
}

#[test]
fn signature_authenticates_exact_bytes_trusted_key_and_domain() {
    let mut bytes = serde_json::to_vec(&fixture()).unwrap();
    let (key, signature) = signed(&bytes);
    bytes.push(b' ');
    assert_eq!(
        verify_release(&bytes, &signature, &key, "1.0.0", Target::MacArm64, 1500).unwrap_err(),
        E::Signature
    );
    bytes.pop();
    let wrong_key = SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes();
    assert_eq!(
        verify_release(
            &bytes,
            &signature,
            &wrong_key,
            "1.0.0",
            Target::MacArm64,
            1500
        )
        .unwrap_err(),
        E::Signature
    );
    assert_eq!(
        verify_release(&bytes, &[0; 64], &key, "1.0.0", Target::MacArm64, 1500).unwrap_err(),
        E::Signature
    );
    let raw_signature = SigningKey::from_bytes(&[7; 32]).sign(&bytes).to_bytes();
    assert_eq!(
        verify_release(
            &bytes,
            &raw_signature,
            &key,
            "1.0.0",
            Target::MacArm64,
            1500
        )
        .unwrap_err(),
        E::Signature
    );
    let invalid_key = (0..=255)
        .map(|byte| [byte; 32])
        .find(|key| ed25519_dalek::VerifyingKey::from_bytes(key).is_err())
        .unwrap();
    assert_eq!(
        verify_release(
            &bytes,
            &signature,
            &invalid_key,
            "1.0.0",
            Target::MacArm64,
            1500
        )
        .unwrap_err(),
        E::Signature
    );
    assert_eq!(
        verify_release(
            &bytes,
            &signature,
            &[0; 32],
            "1.0.0",
            Target::MacArm64,
            1500
        )
        .unwrap_err(),
        E::Signature
    );
}

#[test]
fn enforces_byte_bound_before_authentication_and_strict_json_after_it() {
    let mut bytes = serde_json::to_vec(&fixture()).unwrap();
    bytes.resize(65536, b' ');
    let (key, signature) = signed(&bytes);
    assert!(
        verify_release(&bytes, &signature, &key, "1.0.0", Target::MacArm64, 1500)
            .unwrap()
            .is_some()
    );
    bytes.push(b' ');
    assert_eq!(
        verify_release(&bytes, &[0; 64], &key, "1.0.0", Target::MacArm64, 1500).unwrap_err(),
        E::Size
    );
    let valid = serde_json::to_string(&fixture()).unwrap();
    for bytes in [
        vec![],
        vec![0xff],
        b"private malformed response".to_vec(),
        valid
            .replacen("\"schema\":1", "\"schema\":1,\"schema\":1", 1)
            .into_bytes(),
        format!("{valid}{{}}").into_bytes(),
    ] {
        let (key, signature) = signed(&bytes);
        assert_eq!(
            verify_release(&bytes, &signature, &key, "1.0.0", Target::MacArm64, 1500).unwrap_err(),
            E::Document
        );
    }
    let mut value = fixture();
    value["unexpected"] = json!("private response");
    rejects(&value, E::Document);
    let mut value = fixture();
    value["artifacts"][0]["unexpected"] = json!(true);
    rejects(&value, E::Document);
    let mut value = fixture();
    value.as_object_mut().unwrap().remove("version");
    rejects(&value, E::Document);
}

#[test]
fn rejects_wrong_identity_channel_schema_and_version() {
    for (field, invalid) in [
        ("schema", json!(2)),
        ("application_id", json!("private-other-app")),
        ("channel", json!("beta")),
    ] {
        let mut value = fixture();
        value[field] = invalid;
        rejects(&value, E::Identity);
    }
    for version in [
        "private version",
        "1.2",
        "01.2.3",
        "1.2.3-beta",
        "1.2.3+metadata",
        "18446744073709551616.0.0",
    ] {
        let mut value = fixture();
        value["version"] = json!(version);
        rejects(&value, E::Version);
    }
    assert_eq!(
        check(
            &fixture(),
            "private invalid current",
            Target::MacArm64,
            1500
        )
        .unwrap_err(),
        E::CurrentVersion
    );
    for current in ["1.10.0", "1.10.0+local", "2.0.0", "1.11.0"] {
        assert!(
            check(&fixture(), current, Target::MacArm64, 1500)
                .unwrap()
                .is_none()
        );
    }
    assert!(
        check(&fixture(), "1.10.0-rc.1+local", Target::MacArm64, 1500)
            .unwrap()
            .is_some()
    );
}

#[test]
fn freshness_boundaries_reject_future_expired_inverted_or_excessive_validity() {
    assert!(check(&fixture(), "1.0.0", Target::MacArm64, 1000).is_ok());
    assert!(check(&fixture(), "1.0.0", Target::MacArm64, 1999).is_ok());
    for now in [999, 2000, u64::MAX] {
        assert_eq!(
            check(&fixture(), "1.0.0", Target::MacArm64, now).unwrap_err(),
            E::Freshness
        );
    }
    for expiry in [0, 999, 1000, 605801, u64::MAX] {
        let mut value = fixture();
        value["expires_unix_seconds"] = json!(expiry);
        rejects(&value, E::Freshness);
    }
    let mut value = fixture();
    value["expires_unix_seconds"] = json!(605800);
    assert!(check(&value, "1.0.0", Target::MacArm64, 1500).is_ok());
    value["published_unix_seconds"] = json!(-1);
    rejects(&value, E::Document);
}

#[test]
fn invalid_artifacts_anywhere_fail_even_when_not_selected() {
    for (field, invalid) in [
        ("target", json!("aarch64-pc-windows-msvc")),
        ("format", json!("installer-exe")),
    ] {
        let mut value = fixture();
        value["artifacts"][2][field] = invalid;
        rejects(&value, E::Document);
    }
    let mut value = fixture();
    value["artifacts"][2]["format"] = json!("macos-app-zip");
    rejects(&value, E::Artifacts);
    for size in [0, 2147483649, u64::MAX] {
        let mut value = fixture();
        value["artifacts"][2]["size"] = json!(size);
        rejects(&value, E::Artifacts);
    }
    for hash in [
        "",
        "a",
        "A123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "g123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "0g23456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    ] {
        let mut value = fixture();
        value["artifacts"][2]["sha256"] = json!(hash);
        rejects(&value, E::Artifacts);
    }
    for url in [
        "not a URL",
        "http://releases.example/a.zip",
        "file:///private/secret",
        "https://user@releases.example/a.zip",
        "https://:secret@releases.example/a.zip",
        "https://releases.example/a.zip?q=secret",
        "https://releases.example/a.zip#fragment",
        "https://releases.example:444/a.zip",
    ] {
        let mut value = fixture();
        value["artifacts"][2]["url"] = json!(url);
        rejects(&value, E::Artifacts);
    }
    for size in [1u64, 2147483648] {
        let mut value = fixture();
        value["artifacts"][0]["size"] = json!(size);
        value["artifacts"][0]["url"] = json!("https://releases.example:443/a.zip");
        assert!(check(&value, "1.0.0", Target::MacArm64, 1500).is_ok());
    }
}

#[test]
fn rejects_empty_oversized_duplicate_or_missing_target_artifact_sets() {
    let mut value = fixture();
    value["artifacts"] = json!([]);
    rejects(&value, E::Artifacts);
    let mut value = fixture();
    value["artifacts"] = Value::Array(vec![value["artifacts"][0].clone(); 17]);
    rejects(&value, E::Artifacts);
    let mut value = fixture();
    let duplicate = value["artifacts"][0].clone();
    value["artifacts"].as_array_mut().unwrap().push(duplicate);
    rejects(&value, E::Artifacts);
    let mut value = fixture();
    value["artifacts"].as_array_mut().unwrap().remove(0);
    rejects(&value, E::NoArtifact);
    value["version"] = json!("0.1.0");
    rejects(&value, E::NoArtifact);
}

#[test]
fn errors_are_fixed_redacted_categories() {
    for error in [
        E::Size,
        E::Signature,
        E::Document,
        E::Identity,
        E::Freshness,
        E::Version,
        E::CurrentVersion,
        E::Artifacts,
        E::NoArtifact,
    ] {
        let _: &dyn std::error::Error = &error;
        assert!(!error.to_string().contains("private"));
        assert!(!error.to_string().contains("https://"));
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn rejects_browser_style_url_repairs_and_empty_userinfo_but_allows_unambiguous_paths() {
    for url in [
        "not-a-url",
        " https://releases.example/a.zip",
        "https://releases.example/a.zip\n",
        "https://releases.example/a\tb.zip",
        "https://releases.example/a\u{0000}b.zip",
        "https://releases.example/a\\b.zip",
        "https:///releases.example/a.zip",
        "https://@releases.example/a.zip",
        "https://[invalid/a.zip",
        "https://releases.example/a\u{00a0}b.zip",
    ] {
        let mut value = fixture();
        value["artifacts"][0]["url"] = json!(url);
        rejects(&value, E::Artifacts);
    }
    for url in [
        "https://releases.example",
        "HTTPS://releases.example/path@name.zip",
        "https://releases.example/a%20b.zip",
    ] {
        let mut value = fixture();
        value["artifacts"][0]["url"] = json!(url);
        assert!(check(&value, "1.0.0", Target::MacArm64, 1500).is_ok());
    }
}
