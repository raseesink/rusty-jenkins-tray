use super::*;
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
