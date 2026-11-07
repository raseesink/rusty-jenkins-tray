use super::*;
use std::{cell::Cell, io};
#[test]
fn one_retry_operation_covers_success_transience_and_terminal_errors() {
    for (success, code, user) in [
        (Some(1), 5, false),
        (Some(3), 32, false),
        (Some(3), 33, false),
        (None, 5, false),
        (None, 2, false),
        (None, 5, true),
    ] {
        let mut attempts = 0;
        let mut waits = 0;
        let result = windows_write(
            || {
                attempts += 1;
                if success == Some(attempts) {
                    Ok(())
                } else {
                    let error = io::Error::from_raw_os_error(code);
                    Err(if user {
                        atomicwrites::Error::User(error)
                    } else {
                        atomicwrites::Error::Internal(error)
                    })
                }
            },
            || waits += 1,
        );
        assert_eq!(
            result,
            if success.is_some() {
                Ok(())
            } else {
                Err(ConfigError::Storage)
            }
        );
        assert_eq!(
            attempts,
            success.unwrap_or(if code == 5 && !user { 32 } else { 1 })
        );
        assert_eq!(waits, attempts - 1);
    }
}

#[test]
fn replacement_retries_only_bounded_windows_contention() {
    for code in [5, 32, 33] {
        let attempts = Cell::new(0);
        let waits = Cell::new(0);
        let result = windows_write(
            || {
                attempts.set(attempts.get() + 1);
                if attempts.get() == 3 {
                    Ok(())
                } else {
                    Err(atomicwrites::Error::Internal(io::Error::from_raw_os_error(
                        code,
                    )))
                }
            },
            || waits.set(waits.get() + 1),
        );
        assert_eq!(result, Ok(()));
        assert_eq!((attempts.get(), waits.get()), (3, 2));
    }
    for (code, callback, expected) in [(5, false, 32), (2, false, 1), (5, true, 1)] {
        let attempts = Cell::new(0);
        let waits = Cell::new(0);
        let result = windows_write(
            || {
                attempts.set(attempts.get() + 1);
                let error = io::Error::from_raw_os_error(code);
                Err(if callback {
                    atomicwrites::Error::User(error)
                } else {
                    atomicwrites::Error::Internal(error)
                })
            },
            || waits.set(waits.get() + 1),
        );
        assert_eq!(result, Err(ConfigError::Storage));
        assert_eq!(attempts.get(), expected);
        assert_eq!(waits.get(), expected - 1);
    }
}
