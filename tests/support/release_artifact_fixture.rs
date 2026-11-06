use ed25519_dalek::{Signer, SigningKey};
use rusty_jenkins_tray::release::{Target, VerifiedRelease, verify_release};
use sha2::{Digest, Sha256};

pub fn release(bytes: &[u8]) -> VerifiedRelease {
    let hash: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let document = serde_json::to_vec(&serde_json::json!({
        "schema": 1, "application_id": "org.rustyjenkinstray.app", "channel": "stable",
        "version": "1.0.0", "published_unix_seconds": 1000, "expires_unix_seconds": 2000,
        "artifacts": [{"target": "x86_64-pc-windows-msvc", "format": "windows-portable-zip", "url": "https://releases.example/fixture.zip", "size": bytes.len(), "sha256": hash}]
    })).unwrap();
    let key = SigningKey::from_bytes(&[7; 32]); // public fixture seed, never a publisher key
    let message = [
        b"RustyJenkinsTray release manifest v1\n".as_slice(),
        &document,
    ]
    .concat();
    verify_release(
        &document,
        &key.sign(&message).to_bytes(),
        &key.verifying_key().to_bytes(),
        "0.1.0",
        Target::WindowsX64,
        1500,
    )
    .unwrap()
    .unwrap()
}
