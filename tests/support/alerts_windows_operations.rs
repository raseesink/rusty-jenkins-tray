use super::*;
struct Calls {
    trace: Vec<&'static str>,
    fail: usize,
    missing: bool,
}
impl Calls {
    fn call(&mut self, step: &'static str) -> windows::core::Result<()> {
        self.trace.push(step);
        if self.trace.len() == self.fail {
            Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                -1,
            )))
        } else {
            Ok(())
        }
    }
    fn registry(&mut self, step: &'static str) -> std::io::Result<()> {
        self.call(step).map_err(|_| {
            std::io::Error::new(
                if self.missing {
                    std::io::ErrorKind::NotFound
                } else {
                    std::io::ErrorKind::PermissionDenied
                },
                "private marker",
            )
        })
    }
}
impl AlertOperations for Calls {
    type Key = ();
    type Xml = ();
    type Toast = ();
    type Notifier = ();
    fn open(&mut self, path: &str) -> std::io::Result<()> {
        assert_eq!(path, "Software\\Classes\\AppUserModelId\\fixture");
        self.registry("open")
    }
    fn create(&mut self, path: &str) -> std::io::Result<()> {
        assert_eq!(path, "Software\\Classes\\AppUserModelId\\fixture");
        self.registry("create")
    }
    fn display_name(&mut self, _: &()) -> std::io::Result<()> {
        self.registry("display")
    }
    fn show_in_settings(&mut self, _: &()) -> std::io::Result<()> {
        self.registry("settings")
    }
    fn notifier(&mut self, id: &str) -> windows::core::Result<()> {
        assert_eq!(id, "fixture");
        self.call("notifier")
    }
    fn setting(&mut self, _: &()) -> windows::core::Result<NotificationSetting> {
        self.call("setting")?;
        Ok(NotificationSetting::Enabled)
    }
    fn document(&mut self) -> windows::core::Result<()> {
        self.call("document")
    }
    fn load(&mut self, _: &(), xml: &str) -> windows::core::Result<()> {
        assert_eq!(xml, toast_xml(&AlertMessage::test(false)));
        self.call("load")
    }
    fn toast(&mut self, _: &()) -> windows::core::Result<()> {
        self.call("toast")
    }
    fn show(&mut self, _: &(), _: &()) -> windows::core::Result<()> {
        self.call("show")
    }
}
#[test]
fn alert_operation_failures_stop_at_the_exact_native_boundary() {
    let backend = NativeAlerts {
        application_id: "fixture".into(),
    };
    for (request, expected) in [
        (false, vec!["open", "notifier", "setting"]),
        (
            true,
            vec!["create", "display", "settings", "notifier", "setting"],
        ),
    ] {
        for fail in 0..=expected.len() {
            let mut ops = Calls {
                trace: vec![],
                fail,
                missing: false,
            };
            assert_eq!(
                backend.permission_with(request, &mut ops),
                if fail == 0 {
                    Ok(Permission::Granted)
                } else {
                    Err(AlertError::Native)
                }
            );
            assert_eq!(
                ops.trace,
                expected[..if fail == 0 { expected.len() } else { fail }]
            );
        }
    }
    let mut ops = Calls {
        trace: vec![],
        fail: 1,
        missing: true,
    };
    assert_eq!(
        backend.permission_with(false, &mut ops),
        Ok(Permission::NotDetermined)
    );
    assert_eq!(ops.trace, ["open"]);
    assert_eq!(
        backend.permission_with(
            true,
            &mut Calls {
                trace: vec![],
                fail: 1,
                missing: true
            }
        ),
        Err(AlertError::Native)
    );
    let expected = ["document", "load", "toast", "notifier", "show"];
    for fail in 0..=expected.len() {
        let mut ops = Calls {
            trace: vec![],
            fail,
            missing: false,
        };
        assert_eq!(
            backend.send_with(&AlertMessage::test(false), &mut ops),
            if fail == 0 {
                Ok(())
            } else {
                Err(AlertError::Native)
            }
        );
        assert_eq!(
            ops.trace,
            expected[..if fail == 0 { expected.len() } else { fail }]
        );
    }
}
