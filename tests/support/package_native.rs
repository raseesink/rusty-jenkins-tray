//! Actual producer compatibility, with public synthetic signing material only.
use ed25519_dalek::Signer;
use rusty_jenkins_tray::release::{self, Target};
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path, sync::atomic::AtomicBool};

pub fn verified(path: &Path, target: Target) -> release::VerifiedRelease {
    let mut input = File::open(path).unwrap();
    let mut hash = Sha256::new();
    let mut scratch = [0; 65536];
    loop {
        let n = input.read(&mut scratch).unwrap();
        if n == 0 {
            break;
        }
        hash.update(&scratch[..n]);
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    let (name, format) = match target {
        Target::MacArm64 => ("aarch64-apple-darwin", "macos-app-zip"),
        Target::MacX64 => ("x86_64-apple-darwin", "macos-app-zip"),
        Target::WindowsX64 => ("x86_64-pc-windows-msvc", "windows-portable-zip"),
    };
    let doc = serde_json::to_vec(&serde_json::json!({"schema":1,"application_id":"org.rustyjenkinstray.app","channel":"stable","version":env!("CARGO_PKG_VERSION"),"published_unix_seconds":1000,"expires_unix_seconds":2000,"artifacts":[{"target":name,"format":format,"url":"https://release.example/app.zip","size":input.metadata().unwrap().len(),"sha256":digest}]})).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let signature = key
        .sign(&[release::SIGNING_PREFIX, &doc].concat())
        .to_bytes();
    release::verify_release(
        &doc,
        &signature,
        &key.verifying_key().to_bytes(),
        "0.0.0",
        target,
        1500,
    )
    .unwrap()
    .unwrap()
}

pub fn inspect(path: &Path, target: Target) {
    let verified = verified(path, target);
    let summary = verified
        .inspect_package(
            &mut File::open(path).unwrap(),
            &mut || 1500,
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(summary.target, target);
    assert_eq!(summary.version.to_string(), env!("CARGO_PKG_VERSION"));
}
