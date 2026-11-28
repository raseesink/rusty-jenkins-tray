use rusty_jenkins_tray::release::{Target, VerifiedRelease, verify_release};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};
#[path = "macho.rs"]
pub mod macho;
#[path = "pe.rs"]
pub mod pe;
pub fn signed(bytes: &[u8], target: Target) -> VerifiedRelease {
    signed_at(bytes, target, 1500)
}
pub fn signed_at(bytes: &[u8], target: Target, now: u64) -> VerifiedRelease {
    use ed25519_dalek::Signer;
    let (target_name, format) = match target {
        Target::WindowsX64 => ("x86_64-pc-windows-msvc", "windows-portable-zip"),
        Target::MacArm64 => ("aarch64-apple-darwin", "macos-app-zip"),
        Target::MacX64 => ("x86_64-apple-darwin", "macos-app-zip"),
    };
    let doc=serde_json::to_vec(&serde_json::json!({"schema":1,"application_id":"org.rustyjenkinstray.app","channel":"stable","version":"1.0.0","published_unix_seconds":now - 500,"expires_unix_seconds":now + 500,"artifacts":[{"target":target_name,"format":format,"url":"https://release.example/app.zip","size":bytes.len(),"sha256":hex(bytes)}]})).unwrap();
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let sig = key
        .sign(&[rusty_jenkins_tray::release::SIGNING_PREFIX, &doc].concat())
        .to_bytes();
    verify_release(
        &doc,
        &sig,
        &key.verifying_key().to_bytes(),
        "0.1.0",
        target,
        now,
    )
    .unwrap()
    .unwrap()
}
pub fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub type Entry = (String, Vec<u8>, u32);
pub fn zip(entries: &[Entry]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes, mode) in entries {
        let options = SimpleFileOptions::default()
            .system(zip::System::Unix)
            .compression_method(zip::CompressionMethod::Stored)
            .unix_permissions(*mode);
        if name.ends_with('/') {
            writer.add_directory(name, options).unwrap();
        } else {
            writer.start_file(name, options).unwrap();
            writer.write_all(bytes).unwrap();
        }
    }
    writer.finish().unwrap().into_inner()
}
pub fn windows() -> Vec<Entry> {
    let exe = pe::executable();
    let manifest=serde_json::to_vec(&serde_json::json!({"application_id":"org.rustyjenkinstray.app","product":"Rusty Jenkins Tray","version":"1.0.0","architecture":"x86_64","executable":"rusty-jenkins-tray.exe","sha256":hex(&exe)})).unwrap();
    vec![
        ("RustyJenkinsTray/rusty-jenkins-tray.exe".into(), exe, 0o644),
        ("RustyJenkinsTray/manifest.json".into(), manifest, 0o644),
        (
            "RustyJenkinsTray/README.txt".into(),
            b"fixture instructions".to_vec(),
            0o644,
        ),
    ]
}
pub fn mac() -> Vec<Entry> {
    vec![("Rusty Jenkins Tray.app/".into(),vec![],0o755),("Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray".into(),macho::thin(),0o755),("Rusty Jenkins Tray.app/Contents/Info.plist".into(),br#"<?xml version="1.0"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>org.rustyjenkinstray.app</string><key>CFBundleExecutable</key><string>rusty-jenkins-tray</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>1.0.0</string><key>CFBundleVersion</key><string>1.0.0</string><key>NSHighResolutionCapable</key><true/></dict></plist>"#.to_vec(),0o644),("Rusty Jenkins Tray.app/Contents/Resources/".into(),vec![],0o755),("Rusty Jenkins Tray.app/Contents/_CodeSignature/CodeResources".into(),b"synthetic signature fixture, not trust".to_vec(),0o644),("__MACOSX/Rusty Jenkins Tray.app/Contents/._Info.plist".into(),b"ignored AppleDouble".to_vec(),0o644)]
}
