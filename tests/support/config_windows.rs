use super::*;
use std::{cell::Cell, io};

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
