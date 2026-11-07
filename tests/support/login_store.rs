use super::*;
#[test]
fn native_file_validation_keeps_all_error_kinds_distinct_from_absence() {
    let directory = tempfile::tempdir().unwrap();
    assert_eq!(
        FileStore::new(directory.path().into()).read(),
        Err(Error::Storage)
    );
    let path = directory.path().join("entry");
    fs::write(&path, vec![b'x'; MAX_ENTRY as usize + 1]).unwrap();
    assert_eq!(FileStore::new(path.clone()).read(), Err(Error::Storage));
    fs::write(&path, [255]).unwrap();
    assert_eq!(FileStore::new(path.clone()).read(), Err(Error::Storage));
    fs::write(&path, "valid").unwrap();
    assert_eq!(FileStore::new(path).read(), Ok(Some("valid".into())));
}
#[cfg(windows)]
#[test]
fn sharing_denied_entry_is_an_error_rather_than_absence() {
    use std::os::windows::fs::OpenOptionsExt;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("entry");
    fs::write(&path, "retained").unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    assert_eq!(FileStore::new(path.clone()).read(), Err(Error::Storage));
    drop(held);
    assert_eq!(fs::read_to_string(path).unwrap(), "retained");
}
#[cfg(unix)]
#[test]
fn unreadable_entry_is_an_error_rather_than_absence() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("entry");
    fs::write(&path, "retained").unwrap();
    let permissions = fs::metadata(&path).unwrap().permissions();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o0)).unwrap();
    let result = FileStore::new(path.clone()).read();
    fs::set_permissions(&path, permissions).unwrap();
    assert_eq!(result, Err(Error::Storage));
    assert_eq!(fs::read_to_string(path).unwrap(), "retained");
}
#[test]
fn ancestor_metadata_failures_stop_without_false_absence() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let parent = root.join("missing");
    let store = FileStore::new(parent.join("entry"));
    for at in 0..2 {
        for kind in [io::ErrorKind::PermissionDenied, io::ErrorKind::Other] {
            let mut trace = Vec::new();
            let result = store.read_with_ancestors(&mut |path| {
                trace.push(path.to_owned());
                if trace.len() == at + 1 {
                    Err(io::Error::new(kind, "private backend marker"))
                } else {
                    Err(io::ErrorKind::NotFound.into())
                }
            });
            assert_eq!(result, Err(Error::Storage));
            assert_eq!(trace, [parent.clone(), root.to_owned()][..=at]);
        }
    }
    for is_directory in [true, false] {
        let file = root.join("existing");
        fs::write(&file, b"retained").unwrap();
        let mut trace = Vec::new();
        let result = store.read_with_ancestors(&mut |path| {
            trace.push(path.to_owned());
            if path == parent {
                Err(io::ErrorKind::NotFound.into())
            } else {
                fs::metadata(if is_directory { root } else { &file })
            }
        });
        assert_eq!(
            result,
            if is_directory {
                Ok(None)
            } else {
                Err(Error::Storage)
            }
        );
        assert_eq!(trace, [parent.clone(), root.to_owned()]);
        assert_eq!(fs::read(file).unwrap(), b"retained");
    }
    let existing = root.join("present");
    fs::write(&existing, "stored").unwrap();
    assert_eq!(
        FileStore::new(existing)
            .read_with_ancestors(&mut |_| panic!("existing files do not probe ancestors")),
        Ok(Some("stored".into()))
    );
}
#[test]
fn missing_relative_entries_and_invalid_names_remain_distinct() {
    let temporary = tempfile::NamedTempFile::new_in(".").unwrap();
    let name = temporary.path().file_name().unwrap().to_owned();
    temporary.close().unwrap();
    assert_eq!(FileStore::new(name.into()).read(), Ok(None));
    assert_eq!(
        FileStore::new("invalid\0".into()).read(),
        Err(Error::Storage)
    );
    assert_eq!(FileStore::new(PathBuf::new()).read(), Err(Error::Storage));
}
#[test]
fn bounded_reads_cover_growth_truncation_and_invalid_encoding() {
    assert_eq!(
        read_entry(&mut std::io::Cursor::new(vec![
            b'x';
            MAX_ENTRY as usize + 1
        ])),
        Err(Error::Storage)
    );
    assert_eq!(
        read_entry(&mut std::io::Cursor::new(vec![255])),
        Err(Error::Storage)
    );
    struct Fails;
    impl Read for Fails {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("private path"))
        }
    }
    assert_eq!(read_entry(&mut Fails), Err(Error::Storage));
}
