use super::{NativeAlerts, notification, schedule_delivery, wait};
use crate::{
    alerts::{AlertBackend, AlertMessage, Permission},
    bundle::{self, BundleError, BundleSigner},
};
use std::{
    cell::{Cell, RefCell},
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

const REQUEST_ID: &str = "owned-delivery-fixture";
const BUNDLE_PREFIX: &str = "org.rustyjenkinstray.delivery-probe.";
const TEMP_PREFIX: &str = "rjt-notify-probe-";
const NAME: &str = "Rusty Jenkins Tray Delivery Probe";
const CHILD_ID: &str = "RJT_MACOS_NOTIFICATION_PROBE_CHILD_ID";
const OPT_IN: &str = "RJT_INTERACTIVE_MACOS_ALERT";
const SUCCESS: &str = "Signed fixture verification complete.";
const DELIVERY_TIMEOUT: &str = "Notification Center did not list the fixture before the deadline";
const NATIVE_TIMEOUT: Duration = Duration::from_secs(5);

struct ProbeSigner<'a>(&'a str);

impl BundleSigner for ProbeSigner<'_> {
    fn sign(&mut self, app: &Path) -> Result<(), BundleError> {
        let plist = app.join("Contents/Info.plist");
        for (key, value) in [
            ("CFBundleIdentifier", self.0),
            ("CFBundleName", NAME),
            ("CFBundleDisplayName", NAME),
        ] {
            check_tool(
                Command::new("/usr/bin/plutil")
                    .args(["-replace", key, "-string", value])
                    .arg(&plist),
                BundleError::Metadata,
            )?;
        }
        check_tool(
            Command::new("/usr/bin/codesign")
                .args(["--force", "--sign", "-", "--identifier", self.0])
                .arg(app),
            BundleError::Signing,
        )?;
        check_tool(
            Command::new("/usr/bin/codesign")
                .args(["--verify", "--deep", "--strict"])
                .arg(app),
            BundleError::Signing,
        )
    }
}

fn check_tool(command: &mut Command, failure: BundleError) -> Result<(), BundleError> {
    let output = command.output().map_err(|_| failure)?;
    if output.status.success() {
        Ok(())
    } else {
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        Err(failure)
    }
}

fn is_fixture_id(id: &str) -> bool {
    id.strip_prefix(BUNDLE_PREFIX).is_some_and(|suffix| {
        !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_alphanumeric())
    })
}

fn run_probe(test: &str, action: impl FnOnce()) {
    if let Ok(identity) = std::env::var(CHILD_ID) {
        assert!(
            is_fixture_id(&identity),
            "Invalid fixture bundle identifier"
        );
        assert_eq!(
            bundle::application_identifier().as_deref(),
            Some(identity.as_str()),
            "Running app is not the signed notification fixture"
        );
        action();
        println!("\n{SUCCESS}");
        return;
    }

    assert!(bundle::application_identifier().is_none());
    let dir = tempfile::Builder::new()
        .prefix(TEMP_PREFIX)
        .tempdir()
        .unwrap();
    let suffix = dir
        .path()
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix(TEMP_PREFIX))
        .unwrap();
    let identity = format!("{BUNDLE_PREFIX}{suffix}");
    assert!(is_fixture_id(&identity));
    let app = dir.path().join(format!("{NAME}.app"));
    bundle::package_with_signer(
        &std::env::current_exe().unwrap(),
        &app,
        &mut ProbeSigner(&identity),
    )
    .unwrap();

    let (_, module) = module_path!().split_once("::").unwrap();
    let output = Command::new(app.join("Contents/MacOS").join(bundle::APP_EXECUTABLE))
        .args([
            "--ignored",
            "--exact",
            &format!("{module}::{test}"),
            "--nocapture",
        ])
        .env(CHILD_ID, identity)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    print!("{stdout}");
    eprint!("{stderr}");
    assert!(
        output.status.success() && stdout.lines().any(|line| line == SUCCESS),
        "The signed fixture did not complete verification ({})",
        output.status
    );
}

#[test]
#[ignore = "requires macOS signing; checks a fresh test identity without requesting permission"]
fn signed_delivery_probe_permission_query() {
    run_probe("signed_delivery_probe_permission_query", || {
        assert_eq!(
            NativeAlerts::default().permission(false),
            Ok(Permission::NotDetermined)
        );
    });
}

#[test]
#[ignore = "requires operator opt-in and an interactive macOS notification session"]
fn interactive_macos_notification_delivery() {
    assert_eq!(
        std::env::var(OPT_IN).as_deref(),
        Ok("1"),
        "Set {OPT_IN}=1 from a signed-in macOS desktop to request permission for the fixture"
    );
    if std::env::var_os(CHILD_ID).is_none() {
        eprintln!("Choose Allow for {NAME} when macOS asks for notification permission.");
    }
    run_probe("interactive_macos_notification_delivery", || {
        // The probe allows time for the operator to respond to the same OS permission request.
        assert_eq!(
            wait(
                mac_usernotifications::request_auth(),
                Duration::from_secs(30)
            ),
            Ok(true),
            "macOS did not grant permission to the fixture"
        );
        assert_eq!(
            NativeAlerts::default().permission(false),
            Ok(Permission::Granted)
        );
        verify_delivery(
            REQUEST_ID,
            Duration::from_secs(10),
            submit,
            delivered_ids,
            clean_request,
            Instant::now,
        )
        .unwrap();
        println!("Notification Center listed the exact silent fixture request. Cleanup completed.");
    });
}

fn submit(id: &str) -> Result<(), &'static str> {
    let fixture = AlertMessage {
        title: NAME.into(),
        body: "Silent fixture for Notification Center delivery verification".into(),
        sound: false,
    };
    let receipt = wait(
        schedule_delivery(notification(&fixture).id(id)),
        NATIVE_TIMEOUT,
    )
    .map_err(|_| "macOS did not accept the scheduling request")?;
    if receipt != id {
        return Err("macOS returned an unexpected scheduling receipt");
    }
    println!("macOS accepted scheduling for the silent fixture request.");
    Ok(())
}

fn delivered_ids(timeout: Duration) -> Result<Vec<String>, &'static str> {
    wait(
        async { Ok::<_, ()>(mac_usernotifications::get_delivered_notification_ids().await) },
        timeout,
    )
    .map_err(|_| "Notification Center delivery query timed out")
}

fn clean_request(id: &str) -> Result<(), &'static str> {
    let pending = wait(
        async {
            mac_usernotifications::cancel_pending(id).await;
            Ok::<_, ()>(())
        },
        NATIVE_TIMEOUT,
    );
    let delivered = wait(
        async {
            mac_usernotifications::close_delivered(id).await;
            Ok::<_, ()>(())
        },
        NATIVE_TIMEOUT,
    );
    pending
        .and(delivered)
        .map_err(|_| "Notification Center cleanup timed out")?;
    let pending_ids = wait(
        async { Ok::<_, ()>(mac_usernotifications::get_pending_notification_ids().await) },
        NATIVE_TIMEOUT,
    )
    .map_err(|_| "Notification Center pending query timed out")?;
    if pending_ids
        .iter()
        .chain(&delivered_ids(NATIVE_TIMEOUT)?)
        .any(|entry| entry == id)
    {
        return Err("Notification Center still lists the fixture after cleanup");
    }
    Ok(())
}

fn verify_delivery(
    id: &str,
    timeout: Duration,
    submit: impl FnOnce(&str) -> Result<(), &'static str>,
    mut delivered: impl FnMut(Duration) -> Result<Vec<String>, &'static str>,
    cleanup: impl FnOnce(&str) -> Result<(), &'static str>,
    now: impl Fn() -> Instant,
) -> Result<(), &'static str> {
    let delivery = submit(id).and_then(|()| {
        let deadline = now() + timeout;
        loop {
            let time_left = deadline.saturating_duration_since(now());
            if time_left.is_zero() {
                return Err(DELIVERY_TIMEOUT);
            }
            let ids = delivered(time_left)?;
            if now() >= deadline {
                return Err(DELIVERY_TIMEOUT);
            }
            if ids.iter().any(|entry| entry == id) {
                return Ok(());
            }
            std::thread::sleep(
                deadline
                    .saturating_duration_since(now())
                    .min(Duration::from_millis(100)),
            );
        }
    });
    let cleanup = cleanup(id);
    if let Err(failure) = cleanup
        && delivery.is_err()
    {
        eprintln!("{failure}");
    }
    delivery.and(cleanup)
}

#[test]
fn matching_notification_is_required_and_only_owned_request_is_cleaned() {
    let calls = RefCell::new(Vec::new());
    let mut list_calls = 0;
    let result = verify_delivery(
        REQUEST_ID,
        Duration::from_secs(2),
        |request_id| {
            assert_eq!(request_id, REQUEST_ID);
            calls.borrow_mut().push("send");
            Ok(())
        },
        |_| {
            calls.borrow_mut().push("list");
            list_calls += 1;
            let ids = if list_calls == 1 {
                vec!["another-notification".into()]
            } else {
                vec!["another-notification".into(), REQUEST_ID.into()]
            };
            Ok(ids)
        },
        |request_id| {
            assert_eq!(request_id, REQUEST_ID);
            calls.borrow_mut().push("cleanup");
            Ok(())
        },
        Instant::now,
    );
    assert_eq!(result, Ok(()));
    assert_eq!(calls.into_inner(), ["send", "list", "list", "cleanup"]);
}

#[test]
fn failed_submission_and_unobserved_delivery_still_attempt_cleanup() {
    for (submission, observation, timeout, expected, lists) in [
        (
            Err("scheduling failed"),
            Ok(vec![REQUEST_ID.into()]),
            Duration::from_secs(2),
            "scheduling failed",
            0,
        ),
        (
            Ok(()),
            Ok(vec!["another-notification".into()]),
            Duration::ZERO,
            DELIVERY_TIMEOUT,
            0,
        ),
        (
            Ok(()),
            Err("delivery query failed"),
            Duration::from_secs(2),
            "delivery query failed",
            1,
        ),
        (
            Ok(()),
            Ok(vec![REQUEST_ID.into()]),
            Duration::from_secs(2),
            "cleanup failed",
            1,
        ),
    ] {
        let mut list_calls = 0;
        let mut cleaned = false;
        let result = verify_delivery(
            REQUEST_ID,
            timeout,
            |_| submission,
            |_| {
                list_calls += 1;
                observation.clone()
            },
            |request_id| {
                assert_eq!(request_id, REQUEST_ID);
                cleaned = true;
                Err("cleanup failed")
            },
            Instant::now,
        );
        assert_eq!(result, Err(expected));
        assert_eq!(list_calls, lists);
        assert!(cleaned);
    }
}

#[test]
fn matching_notification_after_deadline_still_fails_and_is_cleaned() {
    let start = Instant::now();
    let clock = Cell::new(start);
    let mut cleaned = false;
    let timeout = Duration::from_secs(1);
    let result = verify_delivery(
        REQUEST_ID,
        timeout,
        |_| Ok(()),
        |time_left| {
            assert_eq!(time_left, timeout);
            clock.set(start + timeout);
            Ok(vec![REQUEST_ID.into()])
        },
        |request_id| {
            assert_eq!(request_id, REQUEST_ID);
            cleaned = true;
            Ok(())
        },
        || clock.get(),
    );
    assert_eq!(result, Err(DELIVERY_TIMEOUT));
    assert!(cleaned);
}

#[test]
fn identity_guard_accepts_only_generated_fixture_names() {
    assert!(is_fixture_id(&format!("{BUNDLE_PREFIX}Ab1234")));
    assert!(!is_fixture_id(bundle::APP_ID));
    assert!(!is_fixture_id(BUNDLE_PREFIX));
    assert!(!is_fixture_id(&format!("{BUNDLE_PREFIX}sub.identity")));
}
