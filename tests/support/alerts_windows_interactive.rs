use super::*;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn a_missing_native_click_fails_positive_and_negative_controls() {
    for expected in [true, false] {
        let (keep_open, witness) = mpsc::sync_channel(1);
        assert_eq!(
            check_click(
                &witness,
                &ActivationHandle::default(),
                expected,
                Duration::ZERO,
                Duration::ZERO,
            ),
            Err("Windows did not report a click on the owned toast")
        );
        drop(keep_open);
    }
}

#[test]
fn a_witnessed_click_requires_the_expected_open_request_state() {
    for (expected, queued, outcome) in [
        (true, true, Ok(())),
        (false, false, Ok(())),
        (
            true,
            false,
            Err("The live registration did not queue an Open request"),
        ),
        (
            false,
            true,
            Err("An inactive registration queued an Open request"),
        ),
    ] {
        let activation = ActivationHandle::default();
        if queued {
            activation.request();
        }
        let (click, witness) = mpsc::sync_channel(1);
        click.try_send(()).unwrap();
        assert_eq!(
            check_click(
                &witness,
                &activation,
                expected,
                Duration::ZERO,
                Duration::ZERO
            ),
            outcome,
        );
    }
}

fn check_click(
    witness: &mpsc::Receiver<()>,
    activation: &ActivationHandle,
    expected: bool,
    click_timeout: Duration,
    callback_timeout: Duration,
) -> Result<(), &'static str> {
    witness
        .recv_timeout(click_timeout)
        .map_err(|_| "Windows did not report a click on the owned toast")?;
    let deadline = std::time::Instant::now() + callback_timeout;
    loop {
        if activation.take() {
            return if expected {
                Ok(())
            } else {
                Err("An inactive registration queued an Open request")
            };
        }
        if std::time::Instant::now() >= deadline {
            return if expected {
                Err("The live registration did not queue an Open request")
            } else {
                Ok(())
            };
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

struct ProbeIdentity {
    id: String,
    key: String,
    _unique: tempfile::TempDir,
}

impl ProbeIdentity {
    fn create() -> Self {
        let unique = tempfile::Builder::new()
            .prefix("rjt-toast-")
            .tempdir()
            .unwrap();
        let suffix = unique.path().file_name().unwrap().to_str().unwrap();
        let id = format!("org.rustyjenkinstray.interactive.{suffix}");
        let key = format!(r"Software\Classes\AppUserModelId\{id}");
        let (_, disposition) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(&key)
            .unwrap();
        assert_eq!(disposition, winreg::enums::REG_CREATED_NEW_KEY);
        Self {
            id,
            key,
            _unique: unique,
        }
    }
}

impl Drop for ProbeIdentity {
    fn drop(&mut self) {
        if let Ok(history) = ToastNotificationManager::History() {
            let _ = history.ClearWithId(&HSTRING::from(&self.id));
        }
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&self.key);
    }
}

#[test]
fn initializes_fresh_owned_windows_permission_without_leaving_a_toast() {
    let identity = ProbeIdentity::create();
    let mut backend = NativeAlerts {
        application_id: identity.id.clone(),
        ..Default::default()
    };
    assert_eq!(backend.permission(false), Ok(Permission::NotDetermined));
    let permission = backend.permission(true).unwrap();
    assert!(matches!(
        permission,
        Permission::Granted | Permission::Denied
    ));
    assert_eq!(backend.permission(false), Ok(permission));
    let owned_history = ToastNotificationManager::History()
        .unwrap()
        .GetHistoryWithId(&HSTRING::from(&identity.id))
        .unwrap();
    assert_eq!(owned_history.Size().unwrap(), 0);
}

struct ShownToast<'a> {
    notifier: &'a ToastNotifier,
    toast: ToastNotification,
    observer: i64,
}

impl Drop for ShownToast<'_> {
    fn drop(&mut self) {
        let _ = self.toast.RemoveActivated(self.observer);
        let _ = self.notifier.Hide(&self.toast);
    }
}

#[test]
#[ignore = "requires an interactive Windows session and three manual clicks on disposable notifications"]
fn interactive_owned_toast_activation() {
    let identity = ProbeIdentity::create();
    let backend = NativeAlerts {
        application_id: identity.id.clone(),
        ..Default::default()
    };
    let mut ops = NativeOperations;
    assert_eq!(
        backend.permission_with(true, &mut ops),
        Ok(Permission::Granted),
        "The interactive test requires Windows notification permission"
    );
    let notifier = ops.notifier(&identity.id).unwrap();
    for control in [Control::Live, Control::Retired, Control::Closed] {
        let title = match control {
            Control::Live => "Live registration",
            Control::Retired => "Retired registration",
            Control::Closed => "Closed session",
        };
        let activation = ActivationHandle::default();
        let message = AlertMessage {
            title: format!("Rusty Jenkins Tray probe · {title}"),
            body: "Click the body of this notification to continue the test.".into(),
            sound: false,
        };
        let xml = ops.document().unwrap();
        ops.load(&xml, &toast_xml(&message)).unwrap();
        let toast = ops.toast(&xml).unwrap();
        let mut registration = ops
            .register_activation(&toast, activation.ticket())
            .unwrap();
        let (click, witness) = mpsc::sync_channel(1);
        let observer = toast
            .Activated(&TypedEventHandler::new(move |_, _| {
                let _ = click.try_send(());
                Ok(())
            }))
            .unwrap();
        let shown = ShownToast {
            notifier: &notifier,
            toast,
            observer,
        };
        match control {
            Control::Live => {}
            Control::Retired => registration.retire().unwrap(),
            Control::Closed => activation.close(),
        }
        println!("Click the toast body for {title} within 30 seconds");
        ops.show(&notifier, &shown.toast).unwrap();
        check_click(
            &witness,
            &activation,
            matches!(control, Control::Live),
            Duration::from_secs(30),
            Duration::from_secs(1),
        )
        .unwrap_or_else(|error| panic!("{title}: {error}"));
        registration.retire().unwrap();
        println!("PASS {title}");
    }
    let key = identity.key.clone();
    drop(identity);
    assert!(
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(key)
            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound),
        "Disposable notification identity still exists"
    );
}

enum Control {
    Live,
    Retired,
    Closed,
}
