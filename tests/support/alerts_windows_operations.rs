use super::*;
#[derive(Default)]
struct Calls {
    trace: Vec<&'static str>,
    fail: usize,
    missing: bool,
    loaded_xml: String,
    last_ticket: Option<crate::alerts::ActivationTicket>,
    settings: VecDeque<Result<NotificationSetting, windows::core::HRESULT>>,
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
    type History = ();
    fn register_activation(
        &mut self,
        _: &(),
        ticket: crate::alerts::ActivationTicket,
    ) -> windows::core::Result<Box<dyn Registration>> {
        self.call("register")?;
        self.last_ticket = Some(ticket.clone());
        struct Lease(crate::alerts::ActivationTicket);
        impl Registration for Lease {
            fn retire(&mut self) -> Result<(), AlertError> {
                self.0.retire();
                Ok(())
            }
        }
        impl Drop for Lease {
            fn drop(&mut self) {
                self.0.retire();
            }
        }
        Ok(Box::new(Lease(ticket)))
    }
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
        self.settings
            .pop_front()
            .unwrap_or(Ok(NotificationSetting::Enabled))
            .map_err(windows::core::Error::from_hresult)
    }
    fn document(&mut self) -> windows::core::Result<()> {
        self.call("document")
    }
    fn load(&mut self, _: &(), xml: &str) -> windows::core::Result<()> {
        self.loaded_xml = xml.into();
        self.call("load")
    }
    fn toast(&mut self, _: &()) -> windows::core::Result<()> {
        self.call("toast")
    }
    fn set_tag(&mut self, _: &(), tag: &str) -> windows::core::Result<()> {
        assert_eq!(tag, "permission");
        self.call("tag")
    }
    fn set_group(&mut self, _: &(), group: &str) -> windows::core::Result<()> {
        assert_eq!(group, "rjt-setup");
        self.call("group")
    }
    fn suppress_popup(&mut self, _: &(), suppress: bool) -> windows::core::Result<()> {
        assert!(suppress);
        self.call("suppress popup")
    }
    fn history(&mut self) -> windows::core::Result<()> {
        self.call("history")
    }
    fn remove_grouped_tag(
        &mut self,
        _: &(),
        tag: &str,
        group: &str,
        id: &str,
    ) -> windows::core::Result<()> {
        assert_eq!((tag, group, id), ("permission", "rjt-setup", "fixture"));
        self.call("remove")
    }
    fn show(&mut self, _: &(), _: &()) -> windows::core::Result<()> {
        self.call("show")
    }
}
#[test]
fn alert_operation_failures_stop_at_the_exact_native_boundary() {
    let mut backend = NativeAlerts {
        application_id: "fixture".into(),
        ..Default::default()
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
                ..Default::default()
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
        ..Default::default()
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
                missing: true,
                ..Default::default()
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
            ..Default::default()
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
        if fail == 0 {
            assert_eq!(ops.loaded_xml, toast_xml(&AlertMessage::test(false)));
        }
    }
}

#[test]
fn missing_windows_setting_requires_explicit_allow() {
    let backend = NativeAlerts {
        application_id: "fixture".into(),
        ..Default::default()
    };
    let missing = SETTING_NOT_FOUND;
    let mut query = Calls {
        settings: [Err(missing)].into(),
        ..Default::default()
    };
    assert_eq!(
        backend.permission_with(false, &mut query),
        Ok(Permission::NotDetermined)
    );
    assert_eq!(query.trace, ["open", "notifier", "setting"]);

    let mut allow = Calls {
        settings: [Err(missing), Ok(NotificationSetting::DisabledForUser)].into(),
        ..Default::default()
    };
    assert_eq!(
        backend.permission_with(true, &mut allow),
        Ok(Permission::Denied),
        "Windows permission must be read again after initializing"
    );
    let expected = [
        "create",
        "display",
        "settings",
        "notifier",
        "setting",
        "document",
        "load",
        "toast",
        "tag",
        "group",
        "suppress popup",
        "history",
        "show",
        "remove",
        "setting",
    ];
    assert_eq!(allow.trace, expected);
    assert_eq!(
        allow.loaded_xml,
        concat!(
            "<toast><visual><binding template=\"ToastGeneric\"><text>Rusty Jenkins Tray</text>",
            "<text>Notification permission setup</text></binding></visual><audio silent=\"true\"/></toast>",
        )
    );

    for (index, step) in expected.iter().enumerate().skip(5) {
        let fail = index + 1;
        let mut allow = Calls {
            fail,
            settings: [Err(missing)].into(),
            ..Default::default()
        };
        assert_eq!(
            backend.permission_with(true, &mut allow),
            Err(AlertError::Native),
            "failure at {step} must be redacted",
        );
        // Even a failed Show can have submitted the toast, so remove its exact entry.
        let calls = fail + usize::from(*step == "show");
        assert_eq!(allow.trace, expected[..calls]);
    }

    let mut allow = Calls {
        settings: [Err(missing), Err(missing)].into(),
        ..Default::default()
    };
    assert_eq!(
        backend.permission_with(true, &mut allow),
        Err(AlertError::Native)
    );
    assert_eq!(allow.trace, expected);
}

#[test]
fn activation_is_registered_before_show_and_failed_show_retires_without_retention() {
    let mut backend = NativeAlerts {
        application_id: "fixture".into(),
        ..Default::default()
    };
    backend.bind_activation(crate::alerts::ActivationHandle::default());
    let expected = ["document", "load", "toast", "register", "notifier", "show"];
    for fail in 0..=expected.len() {
        backend.registrations.clear();
        let mut ops = Calls {
            trace: vec![],
            fail,
            missing: false,
            ..Default::default()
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
        assert_eq!(backend.registrations.len(), usize::from(fail == 0));
        if let Some(ticket) = &ops.last_ticket {
            assert_eq!(
                ticket.request(),
                fail == 0,
                "failed show retires the captured callback"
            );
        }
    }
}

#[test]
fn registration_window_retirement_errors_and_native_callback_tokens_are_closed() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    struct Tracked {
        ticket: crate::alerts::ActivationTicket,
        closed: Arc<AtomicUsize>,
        fail: bool,
    }
    impl Registration for Tracked {
        fn retire(&mut self) -> Result<(), AlertError> {
            self.ticket.retire();
            if self.fail {
                Err(AlertError::Native)
            } else {
                Ok(())
            }
        }
    }
    impl Drop for Tracked {
        fn drop(&mut self) {
            self.ticket.retire();
            self.closed.fetch_add(1, Ordering::SeqCst);
        }
    }
    for (fail, native) in [(false, false), (true, false), (true, true)] {
        let handle = crate::alerts::ActivationHandle::default();
        let oldest = handle.ticket();
        let closed = Arc::new(AtomicUsize::new(0));
        let mut backend = NativeAlerts {
            application_id: "fixture".into(),
            ..Default::default()
        };
        backend.bind_activation(handle.clone());
        backend.registrations.push_back(Box::new(Tracked {
            ticket: oldest.clone(),
            closed: closed.clone(),
            fail,
        }));
        for index in 1..crate::alerts::QUEUE_CAPACITY {
            backend.registrations.push_back(Box::new(Tracked {
                ticket: handle.ticket(),
                closed: closed.clone(),
                fail: fail && index == 3,
            }));
        }
        let mut ops = Calls {
            trace: vec![],
            fail: 0,
            missing: false,
            ..Default::default()
        };
        let message = AlertMessage::test(false);
        // A failed eviction reaches the real send entry point without showing a toast.
        let result = if native {
            backend.send(&message)
        } else {
            backend.send_with(&message, &mut ops)
        };
        assert_eq!(
            result,
            if fail {
                Err(AlertError::Native)
            } else {
                Ok(())
            }
        );
        assert!(!oldest.request());
        assert_eq!(closed.load(Ordering::SeqCst), 1);
        assert_eq!(backend.registrations.len(), if fail { 31 } else { 32 });
        if fail && !native {
            assert!(ops.trace.is_empty());
        }
        assert_eq!(
            backend.shutdown(),
            if fail {
                Err(AlertError::Native)
            } else {
                Ok(())
            }
        );
        assert!(backend.registrations.is_empty());
        drop(backend);
        assert_eq!(closed.load(Ordering::SeqCst), 32);
    }
    let handle = crate::alerts::ActivationHandle::default();
    let ticket = handle.ticket();
    let callback = activation_callback(ticket.clone());
    callback.Invoke(None, None).unwrap();
    assert!(handle.take());
    ticket.retire();
    callback.Invoke(None, None).unwrap();
    assert!(!handle.take());
}

#[test]
fn native_event_lease_retires_before_removal_and_never_retries_failed_removal() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    type Callback = TypedEventHandler<ToastNotification, IInspectable>;
    thread_local! {
        static CALLBACK: std::cell::RefCell<Option<Callback>> = const { std::cell::RefCell::new(None) };
    }
    struct Events {
        fail_add: bool,
        fail_remove: bool,
        removals: Arc<AtomicUsize>,
        ticket: ActivationTicket,
    }
    impl ToastEvents for Events {
        fn add(&self, callback: &Callback) -> windows::core::Result<i64> {
            CALLBACK.with(|slot| *slot.borrow_mut() = Some(callback.clone()));
            if self.fail_add {
                Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                    -1,
                )))
            } else {
                Ok(123)
            }
        }
        fn remove(&self, token: i64) -> windows::core::Result<()> {
            assert_eq!(token, 123);
            assert!(
                !self.ticket.request(),
                "ticket must retire before native removal"
            );
            self.removals.fetch_add(1, Ordering::SeqCst);
            if self.fail_remove {
                Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                    -1,
                )))
            } else {
                Ok(())
            }
        }
    }
    for fail_add in [false, true] {
        for fail_remove in [false, true] {
            for explicit_retire in [false, true] {
                let handle = crate::alerts::ActivationHandle::default();
                let ticket = handle.ticket();
                let removals = Arc::new(AtomicUsize::new(0));
                let events = Events {
                    fail_add,
                    fail_remove,
                    removals: removals.clone(),
                    ticket: ticket.clone(),
                };
                let result = NativeRegistration::new(events, ticket.clone());
                if fail_add {
                    assert!(result.is_err());
                    assert!(!ticket.request());
                } else {
                    let mut registration = result.unwrap();
                    CALLBACK
                        .with(|slot| slot.borrow().as_ref().unwrap().Invoke(None, None).unwrap());
                    assert!(handle.take());
                    if explicit_retire {
                        assert_eq!(
                            registration.retire(),
                            if fail_remove {
                                Err(AlertError::Native)
                            } else {
                                Ok(())
                            }
                        );
                        assert_eq!(registration.retire(), Ok(()));
                    }
                    drop(registration);
                    assert!(!ticket.request());
                }
                CALLBACK.with(|slot| slot.borrow().as_ref().unwrap().Invoke(None, None).unwrap());
                assert!(
                    !handle.take(),
                    "retained delegate cannot act after add failure or retirement"
                );
                assert_eq!(removals.load(Ordering::SeqCst), usize::from(!fail_add));
            }
        }
    }
}

#[test]
fn actual_winrt_event_tokens_are_removed_without_showing_a_notification() {
    let mut ops = NativeOperations;
    let xml = ops.document().unwrap();
    ops.load(&xml, &toast_xml(&AlertMessage::test(false)))
        .unwrap();
    let toast = ops.toast(&xml).unwrap();
    let handle = crate::alerts::ActivationHandle::default();
    let ticket = handle.ticket();
    let mut registration = ops.register_activation(&toast, ticket.clone()).unwrap();
    assert!(ticket.request());
    assert!(handle.take());
    registration.retire().unwrap();
    assert!(!ticket.request());
    registration.retire().unwrap();
    drop(registration);
    let ticket = handle.ticket();
    drop(ops.register_activation(&toast, ticket.clone()).unwrap());
    assert!(!ticket.request());
}
