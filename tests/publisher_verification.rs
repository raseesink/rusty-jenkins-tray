#[path = "support/package_fixture.rs"]
mod fixture;
use fixture::*;
use rusty_jenkins_tray::release::{
    Target,
    publisher::{PublisherError, PublisherPolicy},
};
use std::{io::Cursor, sync::atomic::AtomicBool};
#[path = "support/package_native.rs"]
mod native_fixture;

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

#[test]
#[ignore = "requires independently pinned, publisher-signed matching-version release ZIP; never changes trust stores"]
fn actual_signed_package_requires_pin_and_rejects_private_tampering() {
    use std::{fs, path::PathBuf};
    let archive = PathBuf::from(
        std::env::var_os("RJT_PUBLISHER_FIXTURE_ZIP")
            .expect("set RJT_PUBLISHER_FIXTURE_ZIP to a signed matching-version app ZIP"),
    );
    let pin = std::env::var("RJT_PUBLISHER_FIXTURE_PIN").expect("set RJT_PUBLISHER_FIXTURE_PIN to the independently obtained public team or certificate SHA-256");
    let (target, policy, wrong_policy) = if cfg!(target_os = "macos") {
        (
            if cfg!(target_arch = "aarch64") {
                Target::MacArm64
            } else {
                Target::MacX64
            },
            PublisherPolicy::macos(&pin).unwrap(),
            PublisherPolicy::macos(if pin == "ZZZZZ99999" {
                "ABCDE12345"
            } else {
                "ZZZZZ99999"
            })
            .unwrap(),
        )
    } else {
        (
            Target::WindowsX64,
            PublisherPolicy::windows(&pin).unwrap(),
            PublisherPolicy::windows(&if pin.bytes().all(|b| b == b'0') {
                "ff".repeat(32)
            } else {
                "00".repeat(32)
            })
            .unwrap(),
        )
    };
    // Synthetic metadata authority isolates native trust from production feed provisioning.
    // The archive still must match this checkout's package version and actual product layout.
    native_fixture::inspect(&archive, target);
    let release = native_fixture::verified(&archive, target);
    let prepare = || {
        release
            .prepare_package(
                &mut fs::File::open(&archive).unwrap(),
                &mut || 1500,
                &AtomicBool::new(false),
            )
            .unwrap()
    };
    let prepared = prepare();
    let root = prepared.path().to_owned();
    let approved = prepared
        .verify_publisher(Some(&policy), &mut || 1500, &AtomicBool::new(false))
        .unwrap();
    assert_eq!(approved.path(), root);
    assert_eq!(approved.summary().target, target);
    drop(approved);
    assert!(!root.exists());

    let prepared = prepare();
    let root = prepared.path().to_owned();
    assert_eq!(
        prepared
            .verify_publisher(Some(&wrong_policy), &mut || 1500, &AtomicBool::new(false))
            .unwrap_err(),
        PublisherError::Untrusted
    );
    assert!(!root.exists());

    let prepared = prepare();
    let root = prepared.path().to_owned();
    let file = if target == Target::WindowsX64 {
        root.join(rusty_jenkins_tray::windows_package::EXECUTABLE)
    } else {
        root.join("Contents/Info.plist")
    };
    fs::write(file, b"tampered after preparation").unwrap();
    assert_eq!(
        prepared
            .verify_publisher(Some(&policy), &mut || 1500, &AtomicBool::new(false))
            .unwrap_err(),
        PublisherError::Untrusted
    );
    assert!(!root.exists());
    // The input archive is never modified: it must still satisfy its original signed hash.
    let unchanged = prepare();
    drop(unchanged);
}
