use super::*;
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
