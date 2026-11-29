use std::{
    fs::{self, File, OpenOptions},
    io::Read,
    os::windows::fs::OpenOptionsExt,
};
use windows::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;

#[test]
fn windows_file_boundary_rejects_an_open_directory_as_an_archive() {
    let directory = tempfile::tempdir().unwrap();
    let handle = OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
        .open(directory.path())
        .unwrap();
    let error = super::checked_archive_handle(handle).unwrap_err();
    assert_eq!(error.to_string(), "expected a regular archive");
}

#[test]
fn windows_file_boundary_returns_the_inspected_file_after_its_path_is_replaced() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("archive.zip");
    fs::write(&path, b"original").unwrap();
    let handle = File::open(&path).unwrap();
    fs::rename(&path, directory.path().join("previous.zip")).unwrap();
    fs::write(&path, b"replacement").unwrap();

    let (mut file, length) = super::checked_archive_handle(handle).unwrap();
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).unwrap();
    assert_eq!(length, 8);
    assert_eq!(contents, b"original");
}
