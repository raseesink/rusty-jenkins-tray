use super::*;
#[test]
fn unsupported_os_lock_is_an_error_not_duplicate_or_success() {
    let file = tempfile::tempfile().unwrap();
    assert!(matches!(
        finish_lock(
            file,
            PathBuf::from("unused"),
            Err(TryLockError::Error(io::Error::other("private path")))
        ),
        Err(InstanceError)
    ));
}
