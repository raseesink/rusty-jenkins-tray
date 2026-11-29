use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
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
