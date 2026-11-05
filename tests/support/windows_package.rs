use super::*;
#[path = "pe.rs"]
mod pe;
#[test]
fn staging_faults_and_raced_destinations_clean_up_without_overwrite() {
    struct Fault(u8);
    impl Files for Fault {
        fn stage(&mut self, parent: &Path) -> io::Result<NamedTempFile> {
            if self.0 == 0 {
                return Err(io::Error::other("secret"));
            }
            NativeFiles.stage(parent)
        }
        fn write(&mut self, file: &mut NamedTempFile, bytes: &[u8]) -> Result<(), PackageError> {
            if self.0 == 1 {
                file.write_all(b"partial archive")?;
                return Err(PackageError::Storage);
            }
            NativeFiles.write(file, bytes)
        }
        fn sync(&mut self, file: &NamedTempFile) -> io::Result<()> {
            if self.0 == 2 {
                return Err(io::Error::other("secret"));
            }
            NativeFiles.sync(file)
        }
        fn publish(&mut self, file: NamedTempFile, output: &Path) -> Result<(), PackageError> {
            if self.0 == 3 {
                fs::write(output, b"competing writer")?;
            }
            if self.0 == 4 {
                return Err(PackageError::Storage);
            }
            NativeFiles.publish(file, output)
        }
    }
    for mode in 0..5 {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("app.exe");
        let output = dir.path().join("app.zip");
        fs::write(&input, pe::executable()).unwrap();
        assert_eq!(
            package_with(&input, &output, &mut Fault(mode)),
            Err(if mode == 3 {
                PackageError::Exists
            } else {
                PackageError::Storage
            })
        );
        if mode == 3 {
            assert_eq!(fs::read(&output).unwrap(), b"competing writer");
        } else {
            assert!(!output.exists());
        }
        assert!(!fs::read_dir(dir.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".rusty-windows-")
        }));
    }
    let dir = tempfile::tempdir().unwrap();
    let file = NamedTempFile::new_in(dir.path()).unwrap();
    assert_eq!(
        NativeFiles.publish(file, &dir.path().join("missing/archive.zip")),
        Err(PackageError::Storage)
    );
}

#[test]
fn writer_errors_and_invalid_sections_are_explicit() {
    struct Broken;
    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("secret"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    impl Seek for Broken {
        fn seek(&mut self, _: io::SeekFrom) -> io::Result<u64> {
            Ok(0)
        }
    }
    assert_eq!(archive(Broken, b"fixture"), Err(PackageError::Storage));
    assert_eq!(
        PackageError::from(io::Error::other("secret")),
        PackageError::Storage
    );
    assert!(executable(&pe::executable()).is_some());
    for bytes in [vec![], pe::executable()[..0x190].to_vec()] {
        assert!(executable(&bytes).is_none());
    }
    for (offset, data) in [
        (0x80, 0_u32.to_le_bytes().to_vec()),
        (0x86, 0_u16.to_le_bytes().to_vec()),
        (0x86, 97_u16.to_le_bytes().to_vec()),
        (0x94, 0_u16.to_le_bytes().to_vec()),
        (0x94, 239_u16.to_le_bytes().to_vec()),
        (0xd0, 0x1000_u32.to_le_bytes().to_vec()),
        (0xd4, 100_u32.to_le_bytes().to_vec()),
        (0xd4, 4096_u32.to_le_bytes().to_vec()),
        (0x194, u32::MAX.to_le_bytes().to_vec()),
        (0x19c, 1_u32.to_le_bytes().to_vec()),
    ] {
        let mut bytes = pe::executable();
        bytes[offset..offset + data.len()].copy_from_slice(&data);
        assert!(executable(&bytes).is_none(), "offset {offset:x}");
    }
}

#[test]
fn archive_writer_redacts_all_io_payloads_even_for_dependency_drop_diagnostics() {
    struct Fault;
    impl Write for Fault {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("secret path"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("secret path"))
        }
    }
    impl Seek for Fault {
        fn seek(&mut self, _: io::SeekFrom) -> io::Result<u64> {
            Err(io::Error::other("secret path"))
        }
    }
    let mut writer = RedactedWriter(Fault);
    assert!(
        !writer
            .write(b"x")
            .unwrap_err()
            .to_string()
            .contains("secret")
    );
    assert!(!writer.flush().unwrap_err().to_string().contains("secret"));
    assert!(
        !writer
            .seek(io::SeekFrom::Start(0))
            .unwrap_err()
            .to_string()
            .contains("secret")
    );
    let mut good = RedactedWriter(io::Cursor::new(Vec::new()));
    good.write_all(b"fixture").unwrap();
    good.flush().unwrap();
    assert_eq!(good.seek(io::SeekFrom::Start(2)).unwrap(), 2);
}
