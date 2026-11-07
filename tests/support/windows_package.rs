use super::*;
#[cfg(windows)]
#[test]
fn exclusively_open_input_cannot_be_packaged() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("input.exe");
    fs::write(&source, pe::executable()).unwrap();
    let _held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&source)
        .unwrap();
    let output = dir.path().join("output.zip");
    assert_eq!(package(&source, &output), Err(PackageError::Input));
    assert!(!output.exists());
}
#[test]
fn invalid_storage_paths_fail_without_publishing() {
    assert_eq!(
        package_with(
            Path::new("missing.exe"),
            Path::new("invalid\0.zip"),
            &mut NativeFiles
        ),
        Err(PackageError::Storage)
    );
}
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
        (0x188, b"//!!!!\0\0".to_vec()),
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

#[test]
fn compressed_data_and_central_directory_write_failures_never_succeed() {
    struct Fault {
        cursor: io::Cursor<Vec<u8>>,
        mode: u8,
    }
    impl Write for Fault {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if (self.mode == 2 && bytes.starts_with(b"PK\x01\x02"))
                || (self.mode == 1 && bytes.len() > 4096)
                || self.mode == 0
            {
                return Err(io::Error::other("private writer failure"));
            }
            self.cursor.write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.cursor.flush()
        }
    }
    impl Seek for Fault {
        fn seek(&mut self, position: io::SeekFrom) -> io::Result<u64> {
            self.cursor.seek(position)
        }
    }
    let mut random = 1_u32;
    let bytes = (0..200_000)
        .map(|_| {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            random as u8
        })
        .collect::<Vec<_>>();
    for mode in 0..4 {
        assert_eq!(
            archive(
                Fault {
                    cursor: io::Cursor::new(Vec::new()),
                    mode
                },
                &bytes
            ),
            if mode == 3 {
                Ok(())
            } else {
                Err(PackageError::Storage)
            }
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("not-a-folder");
    fs::write(&file, b"existing file").unwrap();
    assert!(NativeFiles.stage(&file).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"existing file");
}

#[test]
fn gui_images_invalid_subsystems_and_non_executable_sections_have_distinct_outcomes() {
    let mut gui = pe::executable();
    gui[0xdc..0xde].copy_from_slice(&2_u16.to_le_bytes());
    assert!(executable(&gui).is_some());
    gui[0xdc..0xde].copy_from_slice(&1_u16.to_le_bytes());
    assert!(executable(&gui).is_none());
    let mut no_entry = pe::executable();
    no_entry[0x1ac..0x1b0].copy_from_slice(&0x40000020_u32.to_le_bytes());
    assert!(executable(&no_entry).is_none());
}

#[test]
fn preflight_validation_and_real_publication_keep_the_same_error_contract_as_staging() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("input.exe");
    let output = dir.path().join("output.zip");
    assert_eq!(
        package(&source, &dir.path().join("invalid")),
        Err(PackageError::Destination)
    );
    assert_eq!(package(&source, &output), Err(PackageError::Input));
    fs::write(&source, b"invalid image").unwrap();
    assert_eq!(package(&source, &output), Err(PackageError::Input));
    fs::write(&source, pe::executable()).unwrap();
    package(&source, &output).unwrap();
    assert_eq!(package(&source, &output), Err(PackageError::Exists));
    assert_eq!(
        package(&source, &source.join("out.zip")),
        Err(PackageError::Storage)
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::remove_file(&output).unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(package(&source, &output), Err(PackageError::Input));
        fs::set_permissions(&source, fs::Permissions::from_mode(0o644)).unwrap();
    }
}
