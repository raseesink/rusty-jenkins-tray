use super::*;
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
