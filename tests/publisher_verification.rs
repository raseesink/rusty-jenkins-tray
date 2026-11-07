#[path = "support/package_fixture.rs"]
mod fixture;
use fixture::*;
use rusty_jenkins_tray::release::{
    Target,
    publisher::{PublisherError, PublisherPolicy},
};
use std::{io::Cursor, sync::atomic::AtomicBool};

#[test]
fn policy_requires_exact_independent_public_pins() {
    for team in [
        "",
        "ABCDEFGHI",
        "ABCDEFGHIJK",
        "abcdefghij",
        "ABC DEF123",
        "AB\"DEFG123",
        "ÄBCDEFG123",
    ] {
        assert_eq!(
            PublisherPolicy::macos(team).unwrap_err(),
            PublisherError::Policy
        );
    }
    PublisherPolicy::macos("ABCDE12345").unwrap();
    for fingerprint in [
        "",
        "ab",
        &"a".repeat(63),
        &"a".repeat(65),
        &"g".repeat(64),
        &"é".repeat(32),
    ] {
        assert_eq!(
            PublisherPolicy::windows(fingerprint).unwrap_err(),
            PublisherError::Policy
        );
    }
    PublisherPolicy::windows(&"aB".repeat(32)).unwrap();
    PublisherPolicy::windows(&"0123456789abcdef".repeat(4)).unwrap();
}

#[test]
fn absent_policy_wrong_platform_and_control_failures_consume_and_clean() {
    let bytes = zip(&mac());
    let release = signed(&bytes, Target::MacArm64);
    for (policy, time, cancel, error) in [
        (None, 1500, false, PublisherError::Policy),
        (
            Some(PublisherPolicy::windows(&"ab".repeat(32)).unwrap()),
            1500,
            false,
            PublisherError::Platform,
        ),
        (
            Some(PublisherPolicy::macos("ABCDE12345").unwrap()),
            2000,
            false,
            PublisherError::Freshness,
        ),
        (
            Some(PublisherPolicy::macos("ABCDE12345").unwrap()),
            999,
            false,
            PublisherError::Freshness,
        ),
        (
            Some(PublisherPolicy::macos("ABCDE12345").unwrap()),
            1500,
            true,
            PublisherError::Cancelled,
        ),
    ] {
        let prepared = release
            .prepare_package(
                &mut Cursor::new(&bytes),
                &mut || 1500,
                &AtomicBool::new(false),
            )
            .unwrap();
        let path = prepared.path().to_owned();
        let result =
            prepared.verify_publisher(policy.as_ref(), &mut || time, &AtomicBool::new(cancel));
        assert_eq!(result.unwrap_err(), error);
        assert!(!path.exists());
    }
}

#[test]
fn generated_structural_fixture_never_counts_as_publisher_approval() {
    let (target, entries, policy) = if cfg!(target_os = "macos") {
        (
            Target::MacArm64,
            mac(),
            PublisherPolicy::macos("ABCDE12345").unwrap(),
        )
    } else {
        (
            Target::WindowsX64,
            windows(),
            PublisherPolicy::windows(&"ab".repeat(32)).unwrap(),
        )
    };
    let mut universal = entries.clone();
    if target != Target::WindowsX64 {
        universal[1].1 = macho::fat(&universal[1].1);
    }
    for entries in [entries, universal] {
        let bytes = zip(&entries);
        let prepared = signed(&bytes, target)
            .prepare_package(
                &mut Cursor::new(&bytes),
                &mut || 1500,
                &AtomicBool::new(false),
            )
            .unwrap();
        let path = prepared.path().to_owned();
        assert_eq!(
            prepared
                .verify_publisher(Some(&policy), &mut || 1500, &AtomicBool::new(false))
                .unwrap_err(),
            PublisherError::Untrusted
        );
        assert!(!path.exists());
    }
}
