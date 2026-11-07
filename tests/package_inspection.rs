use rusty_jenkins_tray::release::{
    Target, VerifiedRelease,
    package::{InspectionError, PackageSummary},
    verify_release,
};
use sha2::{Digest, Sha256};
use std::{
    io::{Cursor, Write},
    sync::atomic::{AtomicBool, Ordering},
};
use zip::{ZipWriter, write::SimpleFileOptions};
#[path = "support/macho.rs"]
mod macho;
#[path = "support/pe.rs"]
mod pe;

pub fn signed(bytes: &[u8], target: Target) -> VerifiedRelease {
    use ed25519_dalek::Signer;
    let (target_name, format) = match target {
        Target::WindowsX64 => ("x86_64-pc-windows-msvc", "windows-portable-zip"),
        Target::MacArm64 => ("aarch64-apple-darwin", "macos-app-zip"),
        Target::MacX64 => ("x86_64-apple-darwin", "macos-app-zip"),
    };
    let doc=serde_json::to_vec(&serde_json::json!({"schema":1,"application_id":"org.rustyjenkinstray.app","channel":"stable","version":"1.0.0","published_unix_seconds":1000,"expires_unix_seconds":2000,"artifacts":[{"target":target_name,"format":format,"url":"https://release.example/app.zip","size":bytes.len(),"sha256":hex(bytes)}]})).unwrap();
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
        1500,
    )
    .unwrap()
    .unwrap()
}
fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
type Entry = (String, Vec<u8>, u32);
fn zip(entries: &[Entry]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes, mode) in entries {
        let options = SimpleFileOptions::default()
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
fn windows() -> Vec<Entry> {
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
fn mac() -> Vec<Entry> {
    vec![("Rusty Jenkins Tray.app/".into(),vec![],0o755),("Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray".into(),macho::thin(),0o755),("Rusty Jenkins Tray.app/Contents/Info.plist".into(),br#"<?xml version="1.0"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>org.rustyjenkinstray.app</string><key>CFBundleExecutable</key><string>rusty-jenkins-tray</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>1.0.0</string><key>CFBundleVersion</key><string>1.0.0</string><key>NSHighResolutionCapable</key><true/></dict></plist>"#.to_vec(),0o644),("Rusty Jenkins Tray.app/Contents/Resources/".into(),vec![],0o755),("Rusty Jenkins Tray.app/Contents/_CodeSignature/CodeResources".into(),b"synthetic signature fixture, not trust".to_vec(),0o644),("__MACOSX/Rusty Jenkins Tray.app/Contents/._Info.plist".into(),b"ignored AppleDouble".to_vec(),0o644)]
}
fn inspect(bytes: &[u8], target: Target) -> Result<PackageSummary, InspectionError> {
    signed(bytes, target).inspect_package(
        &mut Cursor::new(bytes),
        &mut || 1500,
        &AtomicBool::new(false),
    )
}

#[test]
fn valid_both_platform_packages_and_requested_architecture() {
    let bytes = zip(&windows());
    let summary = inspect(&bytes, Target::WindowsX64).unwrap();
    assert_eq!(summary.entries, 3);
    assert_eq!(summary.target, Target::WindowsX64);
    assert_eq!(summary.version.to_string(), "1.0.0");
    assert!(summary.expanded_bytes > 1024);
    let entries = mac();
    let bytes = zip(&entries);
    assert_eq!(inspect(&bytes, Target::MacArm64).unwrap().entries, 6);
    assert_eq!(
        inspect(&bytes, Target::MacX64),
        Err(InspectionError::Executable)
    );
    let mut x86 = entries.clone();
    x86[1].1[4..8].copy_from_slice(&0x01000007u32.to_le_bytes());
    assert!(inspect(&zip(&x86), Target::MacX64).is_ok());
    let mut universal = entries;
    universal[1].1 = macho::fat(&universal[1].1);
    assert!(inspect(&zip(&universal), Target::MacArm64).is_ok());
    let arm = macho::thin();
    let mut intel = arm.clone();
    intel[4..8].copy_from_slice(&0x01000007u32.to_le_bytes());
    let mut fat = Vec::new();
    for word in [
        0xcafebabeu32,
        2,
        0x0100000c,
        0,
        48,
        arm.len() as u32,
        0,
        0x01000007,
        0,
        48 + arm.len() as u32,
        intel.len() as u32,
        0,
    ] {
        fat.extend_from_slice(&word.to_be_bytes());
    }
    fat.extend_from_slice(&arm);
    fat.extend_from_slice(&intel);
    universal[1].1 = fat;
    assert!(inspect(&zip(&universal), Target::MacArm64).is_ok());
    assert!(inspect(&zip(&universal), Target::MacX64).is_ok());
}

#[test]
fn changed_source_cancellation_and_freshness_never_return_a_summary() {
    let bytes = zip(&windows());
    let release = signed(&bytes, Target::WindowsX64);
    let mut changed = bytes.clone();
    changed[60] ^= 1;
    assert!(matches!(
        release.inspect_package(
            &mut Cursor::new(changed),
            &mut || 1500,
            &AtomicBool::new(false)
        ),
        Err(InspectionError::Artifact(_))
    ));
    for (now, cancelled) in [(2000, false), (999, false), (1500, true)] {
        assert!(matches!(
            release.inspect_package(
                &mut Cursor::new(&bytes),
                &mut || now,
                &AtomicBool::new(cancelled)
            ),
            Err(InspectionError::Artifact(_))
        ));
    }
    let flag = AtomicBool::new(false);
    let mut calls = 0;
    assert!(matches!(
        release.inspect_package(
            &mut Cursor::new(&bytes),
            &mut || {
                calls += 1;
                if calls > 9 {
                    flag.store(true, Ordering::Release);
                }
                1500
            },
            &flag
        ),
        Err(InspectionError::Artifact(_))
    ));
    assert_eq!(bytes, zip(&windows()));
}

#[test]
fn unsafe_alias_and_parent_names_are_rejected_as_whole_packages() {
    for name in [
        "../escape",
        "/absolute",
        "C:/drive",
        "a\\b",
        "a/b\\",
        "a//b",
        "a/./b",
        "a/../b",
        "a/b.",
        "a/b ",
        "a/NUL.txt",
        "a/COM1",
        "a/LPT9.txt",
        "a/PRN",
        "a/AUX",
        "a/CON",
        "a/é",
        "a/\0x",
        "a/line\nx",
        "a//",
    ] {
        let mut entries = mac();
        entries.push((name.into(), vec![], 0o644));
        assert!(
            inspect(&zip(&entries), Target::MacArm64).is_err(),
            "{name:?}"
        );
    }
    for name in [
        "Rusty Jenkins Tray.app/contents/info.plist",
        "Rusty Jenkins Tray.app/Contents/Info.plist/child",
    ] {
        let mut entries = mac();
        entries.push((name.into(), vec![], 0o644));
        assert!(inspect(&zip(&entries), Target::MacArm64).is_err());
    }
    let mut entries = windows();
    entries.push(("RustyJenkinsTray/unlisted".into(), vec![], 0o644));
    assert!(inspect(&zip(&entries), Target::WindowsX64).is_err());
    let mut entries = mac();
    entries[2].0 = "Wrong.app/Contents/Info.plist".into();
    assert!(inspect(&zip(&entries), Target::MacArm64).is_err());
}

#[test]
fn identity_digests_permissions_and_executable_structure_must_match() {
    for field in [
        "application_id",
        "product",
        "version",
        "architecture",
        "executable",
        "sha256",
    ] {
        let mut entries = windows();
        let mut value: serde_json::Value = serde_json::from_slice(&entries[1].1).unwrap();
        value[field] = "wrong".into();
        entries[1].1 = serde_json::to_vec(&value).unwrap();
        assert!(
            inspect(&zip(&entries), Target::WindowsX64).is_err(),
            "{field}"
        );
    }
    let mut entries = windows();
    entries[0].1 = vec![0; 1024];
    assert!(inspect(&zip(&entries), Target::WindowsX64).is_err());
    for key in [
        "CFBundleIdentifier",
        "CFBundleExecutable",
        "CFBundlePackageType",
        "CFBundleShortVersionString",
        "CFBundleVersion",
    ] {
        let mut entries = mac();
        let value = String::from_utf8(entries[2].1.clone())
            .unwrap()
            .replace(&format!("<key>{key}</key>"), "<key>wrong</key>");
        entries[2].1 = value.into_bytes();
        assert!(inspect(&zip(&entries), Target::MacArm64).is_err(), "{key}");
    }
    for plist in [
        b"bplist00".as_slice(),
        b"<broken>",
        b"<plist><dict><key>x</key><array/></dict></plist>",
        b"<plist><dict><key>x</key><string>a</string><key>x</key><string>b</string></dict></plist>",
        b"<plist><dict><key>x</key></dict></plist>",
    ] {
        let mut entries = mac();
        entries[2].1 = String::from_utf8_lossy(plist)
            .replace("<plist>", "<plist version=\"1.0\">")
            .into_bytes();
        assert!(inspect(&zip(&entries), Target::MacArm64).is_err());
    }
    let mut entries = mac();
    entries[1].2 = 0o644;
    assert!(inspect(&zip(&entries), Target::MacArm64).is_err());
    let mut entries = mac();
    entries[1].1 = b"not executable".to_vec();
    assert!(inspect(&zip(&entries), Target::MacArm64).is_err());
}

#[test]
fn malformed_central_headers_crc_links_and_resource_declarations_fail() {
    assert!(inspect(b"not a zip", Target::WindowsX64).is_err());
    let original = zip(&windows());
    let end = original.len() - 22;
    for (offset, value) in [(4, 1u16), (6, 1), (8, 4097), (10, 4097), (10, 0xffff)] {
        let mut bytes = original.clone();
        bytes[end + offset..end + offset + 2].copy_from_slice(&value.to_le_bytes());
        assert!(inspect(&bytes, Target::WindowsX64).is_err());
    }
    let mut changed = original.clone();
    changed[30] = b'X';
    assert!(inspect(&changed, Target::WindowsX64).is_err());
    let central = original
        .windows(4)
        .position(|b| b == b"PK\x01\x02")
        .unwrap();
    let mut changed = original.clone();
    changed[central] = b'X';
    assert!(inspect(&changed, Target::WindowsX64).is_err());
    let mut changed = original.clone();
    changed[8..10].copy_from_slice(&9u16.to_le_bytes());
    changed[central + 10..central + 12].copy_from_slice(&9u16.to_le_bytes());
    assert!(inspect(&changed, Target::WindowsX64).is_err());
    let mut changed = original.clone();
    let pos = changed.windows(4).position(|v| v == b"PE\0\0").unwrap();
    changed[pos] ^= 1;
    assert!(inspect(&changed, Target::WindowsX64).is_err());
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .add_symlink(
            "Rusty Jenkins Tray.app/link",
            "outside",
            SimpleFileOptions::default(),
        )
        .unwrap();
    let bytes = writer.finish().unwrap().into_inner();
    assert!(inspect(&bytes, Target::MacArm64).is_err());
    let mut entries = mac();
    entries[2].1 = vec![b'x'; 65537];
    assert_eq!(
        inspect(&zip(&entries), Target::MacArm64),
        Err(InspectionError::Limit)
    );
}

#[test]
fn generated_windows_package_matches_the_authenticated_producer_contract() {
    #[path = "support/package_native.rs"]
    mod producer;
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("fixture.exe");
    let output = root.path().join("fixture.zip");
    std::fs::write(&input, pe::executable()).unwrap();
    rusty_jenkins_tray::windows_package::package(&input, &output).unwrap();
    let before = std::fs::read(&output).unwrap();
    producer::inspect(&output, Target::WindowsX64);
    assert_eq!(std::fs::read(output).unwrap(), before);
}

#[test]
fn bounded_declarations_missing_entries_and_scalar_ambiguities_are_explicit() {
    let original = zip(&windows());
    let end = original.len() - 22;
    let mut many = original.clone();
    many[end + 8..end + 10].copy_from_slice(&4097u16.to_le_bytes());
    many[end + 10..end + 12].copy_from_slice(&4097u16.to_le_bytes());
    assert_eq!(
        inspect(&many, Target::WindowsX64),
        Err(InspectionError::Limit)
    );
    let mut central = vec![0; 4 * 1024 * 1024 + 1];
    central.extend_from_slice(&original[end..]);
    let end = central.len() - 22;
    central[end + 12..end + 16].copy_from_slice(&(4 * 1024 * 1024 + 1u32).to_le_bytes());
    central[end + 16..end + 20].fill(0);
    assert_eq!(
        inspect(&central, Target::WindowsX64),
        Err(InspectionError::Limit)
    );
    for index in 0..3 {
        let mut entries = windows();
        entries.remove(index);
        assert!(inspect(&zip(&entries), Target::WindowsX64).is_err());
    }
    let mut entries = windows();
    entries.insert(0, ("RustyJenkinsTray/".into(), vec![], 0o755));
    assert!(inspect(&zip(&entries), Target::WindowsX64).is_ok());
    let mut entries = windows();
    entries.push(("Wrong/".into(), vec![], 0o755));
    assert!(inspect(&zip(&entries), Target::WindowsX64).is_err());
    let mut entries = mac();
    entries.push((
        "__MACOSX/Rusty Jenkins Tray.app/not-appledouble".into(),
        vec![],
        0o644,
    ));
    assert!(inspect(&zip(&entries), Target::MacArm64).is_err());
    let empty = ZipWriter::new(Cursor::new(Vec::new()))
        .finish()
        .unwrap()
        .into_inner();
    assert!(inspect(&empty, Target::WindowsX64).is_err());
    for body in [
        "<key>a</key><key>b</key><string>v</string>",
        "<string>orphan</string>",
        "<key>a</key><false/><key>a</key><true/>",
    ] {
        let mut entries = mac();
        entries[2].1 = format!("<plist version=\"1.0\"><dict>{body}</dict></plist>").into_bytes();
        assert_eq!(
            inspect(&zip(&entries), Target::MacArm64),
            Err(InspectionError::Identity)
        );
    }
    let mut entries = mac();
    entries[2].1 = String::from_utf8(entries[2].1.clone())
        .unwrap()
        .replace("version=\"1.0\"><dict>", "version=\"0.9\"><dict>")
        .into_bytes();
    assert_eq!(
        inspect(&zip(&entries), Target::MacArm64),
        Err(InspectionError::Identity)
    );
    let mut entries = windows();
    entries[1].1 = b"invalid json".to_vec();
    assert_eq!(
        inspect(&zip(&entries), Target::WindowsX64),
        Err(InspectionError::Identity)
    );
    for index in [1, 2] {
        let mut entries = mac();
        entries[index].0.push('/');
        entries[index].1.clear();
        assert!(inspect(&zip(&entries), Target::MacArm64).is_err());
    }
    for error in [
        InspectionError::Io,
        InspectionError::Archive,
        InspectionError::Limit,
        InspectionError::Layout,
        InspectionError::Identity,
        InspectionError::Executable,
        InspectionError::Artifact(rusty_jenkins_tray::release::artifact::ArtifactError::Digest),
    ] {
        let message = error.to_string();
        assert!(!message.is_empty());
        assert!(!message.contains("private-input-marker"));
    }
}

#[test]
fn review_declared_expansion_and_raw_name_bounds_precede_body_reads() {
    let mut entries = mac();
    entries.push((
        "Rusty Jenkins Tray.app/Contents/Resources/huge".into(),
        vec![],
        0o644,
    ));
    for (name, size) in [
        (
            "Rusty Jenkins Tray.app/Contents/Resources/huge",
            1024 * 1024 * 1024u32,
        ),
        (
            "Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray",
            256 * 1024 * 1024 + 1,
        ),
    ] {
        let mut bytes = zip(&entries);
        let mut parsed = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let entry = parsed.by_name(name).unwrap();
        let local = entry.header_start() as usize;
        let central = entry.central_header_start() as usize;
        drop(entry);
        drop(parsed);
        bytes[local + 22..local + 26].copy_from_slice(&size.to_le_bytes());
        bytes[central + 24..central + 28].copy_from_slice(&size.to_le_bytes());
        assert_eq!(
            inspect(&bytes, Target::MacArm64),
            Err(InspectionError::Limit)
        );
    }
    let mut bytes = zip(&mac());
    let central = bytes.windows(4).position(|p| p == b"PK\x01\x02").unwrap();
    bytes[30] = 0xff;
    bytes[central + 46] = 0xff;
    assert_eq!(
        inspect(&bytes, Target::MacArm64),
        Err(InspectionError::Layout)
    );
    let mut entries = mac();
    entries.push((
        format!(
            "Rusty Jenkins Tray.app/Contents/Resources/{}",
            "x".repeat(1024)
        ),
        vec![],
        0o644,
    ));
    assert_eq!(
        inspect(&zip(&entries), Target::MacArm64),
        Err(InspectionError::Layout)
    );
    // CRC can match the available data while its declared uncompressed size is wrong.
    for size in [1023u32, 1025] {
        let mut bytes = zip(&windows());
        let central = bytes.windows(4).position(|p| p == b"PK\x01\x02").unwrap();
        bytes[22..26].copy_from_slice(&size.to_le_bytes());
        bytes[central + 24..central + 28].copy_from_slice(&size.to_le_bytes());
        assert!(inspect(&bytes, Target::WindowsX64).is_err());
    }
}

#[test]
fn review_appledouble_root_must_end_at_a_path_component() {
    let mut entries = mac();
    entries.push((
        "__MACOSX/Rusty Jenkins Tray.app-lookalike/._data".into(),
        vec![],
        0o644,
    ));
    assert_eq!(
        inspect(&zip(&entries), Target::MacArm64),
        Err(InspectionError::Layout)
    );
}

#[test]
fn review_plist_root_and_complete_document_are_required() {
    for mode in 0..2 {
        let mut entries = mac();
        let mut text = String::from_utf8(entries[2].1.clone()).unwrap();
        if mode == 0 {
            text = text
                .replace("<plist ", "<wrong ")
                .replace("</plist>", "</wrong>");
        } else {
            text.push_str("<plist version=\"1.0\"><dict/></plist>");
        }
        entries[2].1 = text.into_bytes();
        assert_eq!(
            inspect(&zip(&entries), Target::MacArm64),
            Err(InspectionError::Identity)
        );
    }
    for text in [
        "<plist/>",
        "",
        "<plist><dict></wrong></plist>",
        "<plist><dict><string><nested></nested></string></dict></plist>",
        "<plist><dict>",
        "outside",
        "<![CDATA[outside]]>",
        "&amp;",
    ] {
        let mut entries = mac();
        entries[2].1 = text.as_bytes().to_vec();
        assert_eq!(
            inspect(&zip(&entries), Target::MacArm64),
            Err(InspectionError::Identity)
        );
    }
    let mut entries = mac();
    entries[2].1.extend_from_slice(b"<!DOCTYPE plist>");
    assert_eq!(
        inspect(&zip(&entries), Target::MacArm64),
        Err(InspectionError::Identity)
    );
    let mut entries = mac();
    entries[2].1.extend_from_slice(b"<?xml version=\"1.0\"?>");
    assert_eq!(
        inspect(&zip(&entries), Target::MacArm64),
        Err(InspectionError::Identity)
    );
}

#[test]
fn review_directory_mode_cannot_disagree_with_the_entry_name() {
    let mut bytes = zip(&windows());
    let central = bytes.windows(4).position(|b| b == b"PK\x01\x02").unwrap();
    bytes[central + 38..central + 42].copy_from_slice(&(0o040755u32 << 16).to_le_bytes());
    assert_eq!(
        inspect(&bytes, Target::WindowsX64),
        Err(InspectionError::Layout)
    );
}

#[test]
fn review_shipping_entry_point_handles_every_snapshot_read_and_storage_failure() {
    use rusty_jenkins_tray::release::package::{
        InspectionStorage, NativeInspectionStorage, PackageReader,
    };
    use std::{
        cell::{Cell, RefCell},
        io::{self, Read, Seek, SeekFrom},
        path::{Path, PathBuf},
        rc::Rc,
    };
    struct Fault {
        inner: Cursor<Vec<u8>>,
        calls: Rc<Cell<usize>>,
        at: usize,
        interrupted: bool,
    }
    impl Fault {
        fn check(&self) -> io::Result<()> {
            self.calls.set(self.calls.get() + 1);
            if self.calls.get() == self.at {
                if self.interrupted {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                Err(io::Error::other("private-input-marker"))
            } else {
                Ok(())
            }
        }
    }
    impl Read for Fault {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.check()?;
            self.inner.read(b)
        }
    }
    impl Seek for Fault {
        fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
            self.check()?;
            self.inner.seek(p)
        }
    }
    struct Storage {
        mode: u8,
        at: usize,
        calls: Rc<Cell<usize>>,
        created: Rc<RefCell<Option<PathBuf>>>,
        interrupted: bool,
    }
    impl InspectionStorage for Storage {
        fn directory(&mut self) -> io::Result<tempfile::TempDir> {
            if self.mode == 1 {
                return Err(io::Error::other("private-input-marker"));
            }
            let home = tempfile::tempdir()?;
            *self.created.borrow_mut() = Some(home.path().to_owned());
            Ok(home)
        }
        fn open(&mut self, path: &Path) -> io::Result<Box<dyn PackageReader>> {
            if self.mode == 2 {
                return Err(io::Error::other("private-input-marker"));
            }
            Ok(Box::new(Fault {
                inner: Cursor::new(std::fs::read(path)?),
                calls: self.calls.clone(),
                at: self.at,
                interrupted: self.interrupted,
            }))
        }
    }
    let bytes = zip(&windows());
    let release = signed(&bytes, Target::WindowsX64);
    let cancelled = AtomicBool::new(false);
    let calls = Rc::new(Cell::new(0));
    let created = Rc::new(RefCell::new(None));
    let mut storage = Storage {
        mode: 0,
        at: 0,
        calls: calls.clone(),
        created: created.clone(),
        interrupted: false,
    };
    let summary = release
        .inspect_package_with_storage(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &cancelled,
            &mut storage,
        )
        .unwrap();
    let count = calls.get();
    assert!(!created.borrow().as_ref().unwrap().exists());
    for mode in [1, 2] {
        storage.mode = mode;
        assert_eq!(
            release.inspect_package_with_storage(
                &mut Cursor::new(&bytes),
                &mut || 1500,
                &cancelled,
                &mut storage
            ),
            Err(InspectionError::Io)
        );
        assert!(!created.borrow().as_ref().unwrap().exists());
    }
    storage.mode = 0;
    for (at, interrupted) in (1..=count).flat_map(|at| [(at, false), (at, true)]) {
        calls.set(0);
        storage.at = at;
        storage.interrupted = interrupted;
        let outcome = release.inspect_package_with_storage(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &cancelled,
            &mut storage,
        );
        if let Ok(value) = outcome {
            assert_eq!(value, summary);
        } else {
            assert!(
                !outcome
                    .unwrap_err()
                    .to_string()
                    .contains("private-input-marker")
            );
        }
        assert!(!created.borrow().as_ref().unwrap().exists());
    }
    let mut checks = 0;
    release
        .inspect_package(
            &mut Cursor::new(&bytes),
            &mut || {
                checks += 1;
                1500
            },
            &cancelled,
        )
        .unwrap();
    for expire_at in 1..=checks {
        let mut observed = 0;
        assert_eq!(
            release.inspect_package(
                &mut Cursor::new(&bytes),
                &mut || {
                    observed += 1;
                    if observed == expire_at { 2000 } else { 1500 }
                },
                &cancelled
            ),
            Err(InspectionError::Artifact(
                rusty_jenkins_tray::release::artifact::ArtifactError::Freshness
            ))
        );
    }
    assert!(
        NativeInspectionStorage
            .open(Path::new("/nonexistent-package-fixture/archive.zip"))
            .is_err()
    );
}

#[test]
fn review_universal_slice_cpu_must_match_its_fat_header() {
    let mut entries = mac();
    let mut x86 = macho::thin();
    x86[4..8].copy_from_slice(&0x01000007u32.to_le_bytes());
    entries[1].1 = macho::fat(&x86); // wrapper advertises arm64, payload is x64
    assert_eq!(
        inspect(&zip(&entries), Target::MacArm64),
        Err(InspectionError::Executable)
    );
}
