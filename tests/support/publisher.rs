use super::*;
use std::sync::atomic::Ordering;

fn prepared(target: Target) -> PreparedPackage {
    PreparedPackage::fixture(target)
}

#[test]
fn ownership_transition_checks_both_platforms_and_final_controls() {
    for (target, host, policy) in [
        (
            Target::MacArm64,
            Host::Mac,
            PublisherPolicy::macos("ABCDE12345").unwrap(),
        ),
        (
            Target::WindowsX64,
            Host::Windows,
            PublisherPolicy::windows(&"ab".repeat(32)).unwrap(),
        ),
    ] {
        let owner = prepared(target);
        let path = owner.path().to_owned();
        let approved = verify_with(
            owner,
            Some(&policy),
            &mut || 1500,
            &AtomicBool::new(false),
            host,
            &mut |_, p, _| {
                assert_eq!(p, path);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(approved.path(), path);
        assert_eq!(approved.summary().target, target);
        assert!(!format!("{approved:?}").contains(path.to_str().unwrap()));
        drop(approved);
        assert!(!path.exists());
        for error in [
            PublisherError::Untrusted,
            PublisherError::Unavailable,
            PublisherError::Io,
        ] {
            let owner = prepared(target);
            let path = owner.path().to_owned();
            assert_eq!(
                verify_with(
                    owner,
                    Some(&policy),
                    &mut || 1500,
                    &AtomicBool::new(false),
                    host,
                    &mut |_, _, _| Err(error)
                )
                .unwrap_err(),
                error
            );
            assert!(!path.exists());
        }
        for cancel in [false, true] {
            let owner = prepared(target);
            let path = owner.path().to_owned();
            let flag = AtomicBool::new(false);
            assert_eq!(
                verify_with(
                    owner,
                    Some(&policy),
                    &mut || 1500,
                    &flag,
                    host,
                    &mut |_, _, gate| {
                        if cancel {
                            flag.store(true, Ordering::Release);
                        } else {
                            gate.expires = 1500;
                        }
                        Ok(())
                    }
                )
                .unwrap_err(),
                if cancel {
                    PublisherError::Cancelled
                } else {
                    PublisherError::Freshness
                }
            );
            assert!(!path.exists());
        }
        let owner = prepared(target);
        let path = owner.path().to_owned();
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = verify_with(
                    owner,
                    Some(&policy),
                    &mut || 1500,
                    &AtomicBool::new(false),
                    host,
                    &mut |_, _, _| panic!("private backend marker"),
                );
            }))
            .is_err()
        );
        assert!(!path.exists());
    }
}

#[test]
fn native_operations_use_fixed_tools_arguments_and_stop_on_failure() {
    let flag = AtomicBool::new(false);
    let mut clock = || 1500;
    let mut gate = Gate {
        published: 1000,
        expires: 2000,
        deadline: Instant::now() + Duration::from_secs(30),
        now: &mut clock,
        cancelled: &flag,
    };
    let path = Path::new("/private/owned app/quote'and\"space.app");
    let mac = PublisherPolicy::macos("ABCDE12345").unwrap();
    for failure in [None, Some(0), Some(1)] {
        let mut commands = Vec::new();
        let result = verify_native(&mac, path, &mut gate, None, &mut |spec, _| {
            commands.push(spec.clone());
            if failure == Some(commands.len() - 1) {
                Err(PublisherError::Untrusted)
            } else {
                Ok(vec![])
            }
        });
        assert_eq!(commands.len(), if failure == Some(0) { 1 } else { 2 });
        assert_eq!(commands[0].program, OsString::from("/usr/bin/codesign"));
        assert_eq!(
            &commands[0].args[..4],
            ["--verify", "--deep", "--strict", "--all-architectures"].map(OsString::from)
        );
        let requirement = commands[0].args[4].to_str().unwrap();
        #[cfg(target_os = "macos")]
        assert!(
            std::process::Command::new("/usr/bin/csreq")
                .args(["-r", requirement.strip_prefix("-R").unwrap()])
                .output()
                .unwrap()
                .status
                .success()
        );
        for component in [
            crate::bundle::APP_ID,
            "ABCDE12345",
            "anchor apple generic",
            "certificate 1[field.1.2.840.113635.100.6.2.6] exists",
            "certificate leaf[field.1.2.840.113635.100.6.1.13] exists",
        ] {
            assert!(requirement.contains(component));
        }
        assert_eq!(commands[0].args[5], path);
        assert!(commands[0].env.is_empty());
        if commands.len() == 2 {
            assert_eq!(commands[1].program, OsString::from("/usr/sbin/spctl"));
            assert_eq!(
                commands[1].args,
                vec![
                    OsString::from("--assess"),
                    "--type".into(),
                    "execute".into(),
                    "--ignore-cache".into(),
                    "--no-cache".into(),
                    path.into()
                ]
            );
        }
        assert_eq!(
            result,
            if failure.is_some() {
                Err(PublisherError::Untrusted)
            } else {
                Ok(())
            }
        );
    }
    let mut calls = 0;
    assert_eq!(
        verify_native(&mac, path, &mut gate, None, &mut |_, _| {
            calls += 1;
            flag.store(true, Ordering::Release);
            Ok(vec![])
        }),
        Err(PublisherError::Cancelled)
    );
    assert_eq!(calls, 1);
}

#[test]
fn windows_protocol_requires_exact_versioned_digest_and_literal_path() {
    let flag = AtomicBool::new(false);
    let mut clock = || 1500;
    let mut gate = Gate {
        published: 1000,
        expires: 2000,
        deadline: Instant::now() + Duration::from_secs(30),
        now: &mut clock,
        cancelled: &flag,
    };
    let policy = PublisherPolicy::windows(&"ab".repeat(32)).unwrap();
    let path = Path::new("owned '$();&[literal] app");
    for root in [None, Some(OsString::from("relative"))] {
        assert_eq!(
            verify_native(&policy, path, &mut gate, root, &mut |_, _| panic!(
                "invalid tool root must not run"
            )),
            Err(PublisherError::Unavailable)
        );
    }
    let root = std::env::current_dir().unwrap().join("trusted system");
    let mut documents = vec![
        (
            format!(r#"{{"schema":1,"sha256":"{}"}}"#, "AB".repeat(32)),
            Ok(()),
        ),
        (
            format!(r#"{{"schema":1,"sha256":"{}"}}"#, "cd".repeat(32)),
            Err(PublisherError::Untrusted),
        ),
    ];
    for document in [
        "",
        "{}",
        "[]",
        "null",
        r#"{"schema":2,"sha256":"ab"}"#,
        r#"{"schema":1,"sha256":"ab"}"#,
        r#"{"schema":1,"sha256":4}"#,
        r#"{"schema":1,"sha256":"ab","extra":1}"#,
        r#"{"schema":1,"schema":1,"sha256":"ab"}"#,
        "private backend text",
    ] {
        documents.push((document.into(), Err(PublisherError::Output)));
    }
    for (document, expected) in documents {
        assert_eq!(
            verify_native(
                &policy,
                path,
                &mut gate,
                Some(root.clone().into()),
                &mut |spec, _| {
                    assert_eq!(
                        Path::new(&spec.program),
                        root.join("System32/WindowsPowerShell/v1.0/powershell.exe")
                    );
                    assert_eq!(
                        spec.args,
                        [
                            "-NoLogo",
                            "-NoProfile",
                            "-NonInteractive",
                            "-Command",
                            WINDOWS_CHECK
                        ]
                        .map(OsString::from)
                    );
                    assert!(!WINDOWS_CHECK.contains(path.to_str().unwrap()));
                    assert!(WINDOWS_CHECK.contains("-LiteralPath $env:RJT_PUBLISHER_FILE"));
                    assert!(WINDOWS_CHECK.contains("-cne 'Valid'"));
                    assert!(WINDOWS_CHECK.contains("-cne 'Authenticode'"));
                    assert_eq!(spec.env[0].1, path.join(crate::windows_package::EXECUTABLE));
                    assert_eq!(
                        spec.env[1].1,
                        root.join("System32/WindowsPowerShell/v1.0/Modules")
                    );
                    Ok(document.as_bytes().to_vec())
                }
            ),
            expected
        );
    }
    assert_eq!(
        verify_native(
            &policy,
            path,
            &mut gate,
            Some(root.into()),
            &mut |_, _| Err(PublisherError::Untrusted)
        ),
        Err(PublisherError::Untrusted)
    );
    for error in [
        PublisherError::Policy,
        PublisherError::Platform,
        PublisherError::Cancelled,
        PublisherError::Freshness,
        PublisherError::Timeout,
        PublisherError::Output,
        PublisherError::Unavailable,
        PublisherError::Untrusted,
        PublisherError::Io,
    ] {
        assert!(!error.to_string().contains("backend"));
        let _: &dyn std::error::Error = &error;
    }
}
