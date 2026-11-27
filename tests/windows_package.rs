use rusty_jenkins_tray::windows_package::{self, PackageError};
use std::{fs, path::Path};
#[path = "support/pe.rs"]
mod pe;

#[test]
fn validated_input_rejects_non_windows_dll_wrong_architecture_and_bad_entries() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("app.exe");
    let output = dir.path().join("app.zip");
    for data in [
        vec![],
        b"not a PE executable".to_vec(),
        pe::executable()[..600].to_vec(),
    ] {
        fs::write(&input, data).unwrap();
        assert_eq!(
            windows_package::package(&input, &output),
            Err(PackageError::Input)
        );
        assert!(!output.exists());
    }
    for (offset, data) in [
        (0x84, 0xaa64_u16.to_le_bytes().to_vec()),
        (0x96, 0x2022_u16.to_le_bytes().to_vec()),
        (0x96, 0x20_u16.to_le_bytes().to_vec()),
        (0x98, 0x10b_u16.to_le_bytes().to_vec()),
        (0xdc, 1_u16.to_le_bytes().to_vec()),
        (0xa8, 0_u32.to_le_bytes().to_vec()),
        (0xa8, 0x1200_u32.to_le_bytes().to_vec()),
        (0x19c, u32::MAX.to_le_bytes().to_vec()),
        (0x1ac, 0x40000020_u32.to_le_bytes().to_vec()),
    ] {
        let mut bytes = pe::executable();
        bytes[offset..offset + data.len()].copy_from_slice(&data);
        fs::write(&input, bytes).unwrap();
        assert_eq!(
            windows_package::package(&input, &output),
            Err(PackageError::Input),
            "offset {offset:x}"
        );
        assert!(!output.exists());
    }
    fs::write(&input, pe::executable()).unwrap();
    windows_package::package(&input, &output).unwrap();
    assert!(output.is_file());
    assert_eq!(
        windows_package::package(&input, &output),
        Err(PackageError::Exists)
    );
    assert_eq!(
        windows_package::package(&input, Path::new("bad.txt")),
        Err(PackageError::Destination)
    );
}

#[test]
fn archive_has_only_declared_files_exact_bytes_digest_and_reproducible_metadata() {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("arbitrary-name.exe");
    let first = dir.path().join("nested/one.zip");
    let second = dir.path().join("two.zip");
    let bytes = pe::executable();
    fs::write(&source, &bytes).unwrap();
    fs::write(dir.path().join("settings.json"), b"private settings").unwrap();
    fs::write(dir.path().join("token"), b"private credential").unwrap();
    windows_package::package(&source, &first).unwrap();
    windows_package::package(&source, &second).unwrap();
    assert_eq!(fs::read(&first).unwrap(), fs::read(&second).unwrap());
    let mut zip = zip::ZipArchive::new(fs::File::open(&first).unwrap()).unwrap();
    let names = zip
        .file_names()
        .map(|name| name.unwrap().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        vec![
            "RustyJenkinsTray/rusty-jenkins-tray.exe",
            "RustyJenkinsTray/manifest.json",
            "RustyJenkinsTray/README.txt"
        ]
    );
    assert_eq!(zip.len(), 3);
    let mut executable = Vec::new();
    zip.by_name(&names[0])
        .unwrap()
        .read_to_end(&mut executable)
        .unwrap();
    assert_eq!(executable, bytes);
    let manifest: serde_json::Value =
        serde_json::from_reader(zip.by_name("RustyJenkinsTray/manifest.json").unwrap()).unwrap();
    assert_eq!(
        manifest["sha256"],
        Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    assert_eq!(
        manifest["application_id"],
        rusty_jenkins_tray::bundle::APP_ID
    );
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["architecture"], "x86_64");
    assert_eq!(manifest["executable"], "rusty-jenkins-tray.exe");
    let mut readme = String::new();
    zip.by_name("RustyJenkinsTray/README.txt")
        .unwrap()
        .read_to_string(&mut readme)
        .unwrap();
    assert!(readme.contains("unsigned") && readme.contains("Credential Manager"));
    assert!(readme.contains("a graphics adapter supported by Wgpu"));
    assert!(readme.contains("Local release builds use a static C runtime."));
    assert!(!readme.contains("working OpenGL driver"));
    assert!(readme.contains(r"%APPDATA%\RustyJenkinsTray\settings.json"));
    assert!(readme.contains("Open to reopen or Quit to exit."));
    zip.extract(dir.path().join("extracted")).unwrap();
    assert_eq!(
        fs::read(
            dir.path()
                .join("extracted/RustyJenkinsTray/rusty-jenkins-tray.exe")
        )
        .unwrap(),
        bytes
    );
}

#[test]
fn cli_help_errors_success_and_existing_directory_are_safe() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("app.exe");
    let output = dir.path().join("out.zip");
    let command = env!("CARGO_BIN_EXE_package-windows");
    let help = std::process::Command::new(command)
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout).unwrap().contains("Usage:"));
    for args in [
        vec![],
        vec!["secret-file"],
        vec!["secret-file", "bad.txt"],
        vec!["secret-file", "output.zip"],
    ] {
        let result = std::process::Command::new(command)
            .args(args)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(
            !String::from_utf8(result.stderr)
                .unwrap()
                .contains("secret-file")
        );
    }
    fs::write(&source, pe::executable()).unwrap();
    let result = std::process::Command::new(command)
        .args([&source, &output])
        .output()
        .unwrap();
    assert!(result.status.success());
    fs::remove_file(&output).unwrap();
    fs::create_dir(&output).unwrap();
    assert_eq!(
        windows_package::package(&source, &output),
        Err(PackageError::Exists)
    );
    assert!(output.is_dir());
    assert_eq!(
        windows_package::package(dir.path(), &dir.path().join("empty.zip")),
        Err(PackageError::Input)
    );
    for error in [
        PackageError::Arguments,
        PackageError::Input,
        PackageError::Destination,
        PackageError::Exists,
        PackageError::Storage,
    ] {
        assert!(!error.to_string().contains("secret"));
        let _: &dyn std::error::Error = &error;
    }
}
#[cfg(unix)]
#[test]
fn dangling_symlink_destination_and_unreadable_input_are_preserved() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("app.exe");
    let output = dir.path().join("out.zip");
    fs::write(&source, pe::executable()).unwrap();
    symlink(dir.path().join("absent"), &output).unwrap();
    assert_eq!(
        windows_package::package(&source, &output),
        Err(PackageError::Exists)
    );
    assert!(
        fs::symlink_metadata(&output)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    fs::remove_file(&output).unwrap();
    fs::set_permissions(&source, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(
        windows_package::package(&source, &output),
        Err(PackageError::Input)
    );
    fs::set_permissions(&source, fs::Permissions::from_mode(0o644)).unwrap();
    let invalid_parent = dir.path().join("app.exe/out.zip");
    assert_eq!(
        windows_package::package(&source, &invalid_parent),
        Err(PackageError::Storage)
    );
}
