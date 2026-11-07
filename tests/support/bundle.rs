use super::*;
#[test]
fn input_and_destination_validation_cover_success_and_failure_together() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("executable");
    assert_eq!(absent(&path), Ok(()));
    assert_eq!(validate_input(&path), Err(BundleError::Input));
    assert_eq!(validate_input(directory.path()), Err(BundleError::Input));
    fs::write(&path, b"invalid image").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert_eq!(validate_input(&path), Err(BundleError::Input));
    assert_eq!(absent(&path), Err(BundleError::Exists));
    fs::write(&path, macho::thin()).unwrap();
    assert_eq!(validate_input(&path), Ok(()));
}
#[cfg(windows)]
#[test]
fn exclusively_open_input_cannot_be_bundled() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("input");
    fs::write(&source, macho::thin()).unwrap();
    let _held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&source)
        .unwrap();
    assert_eq!(validate_input(&source), Err(BundleError::Input));
}
#[test]
fn invalid_storage_paths_fail_without_publishing() {
    assert_eq!(
        absent(Path::new("invalid\0.app")),
        Err(BundleError::Storage)
    );
    #[cfg(windows)]
    assert_eq!(
        MacSigner.sign(Path::new("fixture.app")),
        Err(BundleError::Metadata)
    );
}
#[path = "macho.rs"]
mod macho;
#[test]
fn executable_validation_requires_a_supported_image_and_file_backed_entry() {
    assert!(executable(&macho::thin()));
    assert!(executable(&macho::fat(&macho::thin())));
    for bytes in [
        vec![],
        vec![0; 8],
        macho::fat(b"bad"),
        macho::fat(b"!<arch>\n"),
        vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 0],
    ] {
        assert!(!executable(&bytes));
    }
    for (offset, value) in [(12, 1u32), (4, 12), (92, 0), (112, 8192)] {
        let mut bytes = macho::thin();
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(!executable(&bytes));
    }
    let mut x86 = macho::thin();
    x86[4..8].copy_from_slice(&0x01000007u32.to_le_bytes());
    assert!(executable(&x86));
}
#[test]
fn malformed_segment_and_entry_arithmetic_returns_input_error_without_panicking() {
    for (address, offset, entry) in [(0u64, 1u64, 128u64), (u64::MAX, 0, 128)] {
        let mut bytes = macho::thin();
        bytes[56..64].copy_from_slice(&address.to_le_bytes());
        bytes[72..80].copy_from_slice(&offset.to_le_bytes());
        bytes[112..120].copy_from_slice(&entry.to_le_bytes());
        assert!(!executable(&bytes));
    }
}
#[test]
fn truncated_commands_and_invalid_ranges_are_rejected() {
    for bytes in [
        vec![0xcf, 0xfa, 0xed, 0xfe],
        vec![0xca, 0xfe, 0xba, 0xbe],
        vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 1],
    ] {
        assert!(!executable(&bytes));
    }
    for (offset, value) in [
        (0, 0xfeedfaceu32), // 32-bit image
        (20, 4096),         // truncated command area
        (16, 3),            // missing command header
        (36, 0),            // non-progressing command
        (36, 10),           // unaligned command
        (36, 128),          // extends beyond command area
        (36, 8),            // typed command too small
        (64, 0),            // file data exceeds virtual segment
        (20, 104),          // bytes beyond file
    ] {
        let mut bytes = macho::thin();
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(!executable(&bytes), "offset {offset}, value {value}");
    }
    let mut overflow = macho::thin();
    overflow[72..80].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(!executable(&overflow));
    let mut missing_entry = macho::thin();
    missing_entry[16..20].copy_from_slice(&1u32.to_le_bytes());
    assert!(!executable(&missing_entry));
    let mut below_segment = macho::thin();
    below_segment[72..80].copy_from_slice(&1u64.to_le_bytes());
    below_segment[80..88].copy_from_slice(&128u64.to_le_bytes());
    below_segment[112..120].copy_from_slice(&0u64.to_le_bytes());
    assert!(!executable(&below_segment));
    let mut extra_bytes = macho::thin();
    extra_bytes.extend([0; 8]);
    extra_bytes[20..24].copy_from_slice(&104u32.to_le_bytes());
    assert!(!executable(&extra_bytes));
    let mut extra_command = macho::thin();
    extra_command.splice(128..128, [0u8, 0, 0, 0, 8, 0, 0, 0]);
    extra_command[16..20].copy_from_slice(&3u32.to_le_bytes());
    extra_command[20..24].copy_from_slice(&104u32.to_le_bytes());
    extra_command[80..88].copy_from_slice(&137u64.to_le_bytes());
    extra_command[112..120].copy_from_slice(&136u64.to_le_bytes());
    assert!(executable(&extra_command));
}
#[test]
fn signing_steps_stop_on_failure_and_tool_errors_are_redacted() {
    for fail in 0..4 {
        let mut calls = 0;
        let result = seal(Path::new("fixture.app"), &mut |command, error| {
            assert!(matches!(
                command.get_program().to_str(),
                Some("/usr/bin/plutil" | "/usr/bin/codesign")
            ));
            calls += 1;
            if calls == fail { Err(error) } else { Ok(()) }
        });
        assert_eq!(result.is_ok(), fail == 0);
        assert_eq!(calls, if fail == 0 { 3 } else { fail });
    }
    let current = std::env::current_exe().unwrap();
    assert!(run_tool(Command::new(&current).arg("--list"), BundleError::Signing).is_ok());
    assert_eq!(
        run_tool(
            Command::new(&current).arg("--invalid-test-option"),
            BundleError::Signing
        ),
        Err(BundleError::Signing)
    );
    let directory = tempfile::tempdir().unwrap();
    assert_eq!(
        run_tool(
            &mut Command::new(directory.path().join("missing-command")),
            BundleError::Signing
        ),
        Err(BundleError::Signing)
    );
}
struct FaultFiles {
    step: usize,
    fail: usize,
    kind: io::ErrorKind,
}
impl FaultFiles {
    fn check(&mut self) -> io::Result<()> {
        self.step += 1;
        if self.step == self.fail {
            Err(io::Error::from(self.kind))
        } else {
            Ok(())
        }
    }
}
impl BundleFiles for FaultFiles {
    fn parent(&mut self, path: &Path) -> io::Result<()> {
        self.check()?;
        NativeFiles.parent(path)
    }
    fn staging(&mut self, parent: &Path) -> io::Result<tempfile::TempDir> {
        self.check()?;
        NativeFiles.staging(parent)
    }
    fn directory(&mut self, path: &Path, recursive: bool) -> io::Result<()> {
        self.check()?;
        NativeFiles.directory(path, recursive)
    }
    fn copy(&mut self, source: &Path, destination: &Path) -> io::Result<u64> {
        self.check()?;
        NativeFiles.copy(source, destination)
    }
    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.check()?;
        NativeFiles.write(path, bytes)
    }
    fn publish(&mut self, source: &Path, destination: &Path) -> io::Result<()> {
        self.check()?;
        NativeFiles.publish(source, destination)
    }
}
struct Signer(bool);
impl BundleSigner for Signer {
    fn sign(&mut self, _: &Path) -> Result<(), BundleError> {
        if self.0 {
            Err(BundleError::Signing)
        } else {
            Ok(())
        }
    }
}
#[test]
fn all_staging_failures_clean_the_private_directory() {
    for fail in 0..=7 {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("binary");
        fs::write(&input, b"fixture").unwrap();
        let output = directory.path().join("Output.app");
        let mut files = FaultFiles {
            step: 0,
            fail,
            kind: io::ErrorKind::PermissionDenied,
        };
        let result = stage_and_publish(
            &input,
            &output,
            directory.path(),
            "0.1.0",
            &mut Signer(false),
            &mut files,
        );
        assert_eq!(result.is_ok(), fail == 0);
        assert_eq!(
            fs::read_dir(directory.path()).unwrap().count(),
            if fail == 0 { 2 } else { 1 }
        );
    }
    for (version, sign_fail, fail, kind, expected) in [
        ("bad", false, 0, io::ErrorKind::Other, BundleError::Version),
        ("0.1.0", true, 0, io::ErrorKind::Other, BundleError::Signing),
        (
            "0.1.0",
            false,
            7,
            io::ErrorKind::AlreadyExists,
            BundleError::Exists,
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("binary");
        fs::write(&input, b"fixture").unwrap();
        let output = directory.path().join("Output.app");
        assert_eq!(
            stage_and_publish(
                &input,
                &output,
                directory.path(),
                version,
                &mut Signer(sign_fail),
                &mut FaultFiles {
                    step: 0,
                    fail,
                    kind
                }
            ),
            Err(expected)
        );
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}
