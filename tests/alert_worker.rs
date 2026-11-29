use rusty_jenkins_tray::alerts::{
    AlertBackend, AlertError, AlertMessage, AlertService, Permission, QUEUE_CAPACITY,
};
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
#[derive(Default)]
struct State {
    calls: Vec<bool>,
    sent: Vec<AlertMessage>,
}
struct Backend {
    state: Arc<Mutex<State>>,
    permission: Result<Permission, AlertError>,
    send: Result<(), AlertError>,
}
impl AlertBackend for Backend {
    fn permission(&mut self, request: bool) -> Result<Permission, AlertError> {
        self.state.lock().unwrap().calls.push(request);
        self.permission
    }
    fn send(&mut self, m: &AlertMessage) -> Result<(), AlertError> {
        self.state.lock().unwrap().sent.push(m.clone());
        self.send
    }
}
fn settle(s: &mut AlertService, ready: impl Fn(&AlertService) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        s.poll();
        if ready(s) {
            break;
        }
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
}
#[test]
fn permission_actions_are_explicit_and_every_send_rechecks_permission() {
    for permission in [
        Permission::Granted,
        Permission::Denied,
        Permission::NotDetermined,
        Permission::Unknown,
    ] {
        let state = Arc::new(Mutex::new(State::default()));
        let mut s = AlertService::spawn(Box::new(Backend {
            state: state.clone(),
            permission: Ok(permission),
            send: Ok(()),
        }));
        s.check().unwrap();
        settle(&mut s, |s| !s.management_pending());
        assert_eq!(s.permission, permission);
        assert_eq!(state.lock().unwrap().calls, vec![false]);
        s.allow().unwrap();
        settle(&mut s, |s| !s.management_pending());
        assert_eq!(state.lock().unwrap().calls, vec![false, true]);
        s.submit(AlertMessage::test(false)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let state = state.lock().unwrap();
            if state.calls.len() == 3
                && (permission != Permission::Granted || !state.sent.is_empty())
            {
                break;
            }
            drop(state);
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        s.stop();
        s.join().unwrap();
        s.poll();
        assert_eq!(
            state.lock().unwrap().sent.len(),
            usize::from(permission == Permission::Granted)
        );
        assert!(!permission.label().is_empty());
    }
}
struct Gated {
    entered: mpsc::Sender<()>,
    release: mpsc::Receiver<()>,
    state: Arc<Mutex<State>>,
}
impl AlertBackend for Gated {
    fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
        self.entered.send(()).unwrap();
        self.release
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| AlertError::Worker)?;
        Ok(Permission::Granted)
    }
    fn send(&mut self, m: &AlertMessage) -> Result<(), AlertError> {
        self.state.lock().unwrap().sent.push(m.clone());
        Ok(())
    }
}
#[test]
fn bounded_queue_invalidates_and_stop_prevents_send_after_delayed_permission() {
    for stop in [false, true] {
        let (entered, started) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let state = Arc::new(Mutex::new(State::default()));
        let mut s = AlertService::spawn(Box::new(Gated {
            entered,
            release: wait,
            state: state.clone(),
        }));
        s.submit(AlertMessage::test(false)).unwrap();
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        for _ in 0..QUEUE_CAPACITY {
            s.submit(AlertMessage::test(true)).unwrap();
        }
        assert_eq!(
            s.submit(AlertMessage::test(false)),
            Err(AlertError::QueueFull)
        );
        assert_eq!(s.check(), Err(AlertError::QueueFull));
        assert!(!s.management_pending());
        if stop {
            s.stop();
        } else {
            s.invalidate();
        }
        release.send(()).unwrap();
        if !stop {
            let deadline = Instant::now() + Duration::from_secs(2);
            while let Err(error) = s.check() {
                assert_eq!(error, AlertError::QueueFull);
                assert!(Instant::now() < deadline);
                thread::yield_now();
            }
            started.recv_timeout(Duration::from_secs(2)).unwrap();
            assert_eq!(s.allow(), Err(AlertError::Busy));
            release.send(()).unwrap();
            settle(&mut s, |s| !s.management_pending());
        }
        s.stop();
        s.join().unwrap();
        assert!(s.is_finished());
        assert_eq!(s.submit(AlertMessage::test(false)), Err(AlertError::Closed));
        assert!(state.lock().unwrap().sent.is_empty());
    }
}
#[test]
fn backend_errors_and_panics_are_redacted_and_drop_joins() {
    for (permission, send) in [
        (Err(AlertError::Native), Ok(())),
        (Ok(Permission::Granted), Err(AlertError::Native)),
    ] {
        let mut s = AlertService::spawn(Box::new(Backend {
            state: Arc::new(Mutex::new(State::default())),
            permission,
            send,
        }));
        s.submit(AlertMessage::test(false)).unwrap();
        settle(&mut s, |s| s.error.is_some());
        assert_eq!(s.error, Some(AlertError::Native));
    }
    struct Panics;
    impl AlertBackend for Panics {
        fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
            panic!("fixture panic")
        }
        fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
            unreachable!()
        }
    }
    let mut s = AlertService::spawn(Box::new(Panics));
    s.allow().unwrap();
    settle(&mut s, |s| s.error == Some(AlertError::Worker));
    assert_eq!(s.submit(AlertMessage::test(false)), Err(AlertError::Closed));
    assert_eq!(s.join(), Err(AlertError::Worker));
    s.join().unwrap();
    for e in [
        AlertError::Native,
        AlertError::Timeout,
        AlertError::Permission,
        AlertError::QueueFull,
        AlertError::Busy,
        AlertError::Closed,
        AlertError::Worker,
    ] {
        assert!(!e.to_string().is_empty());
        let _: &dyn std::error::Error = &e;
    }
}
#[test]
fn completed_delivery_results_are_discarded_after_configuration_invalidation() {
    let state = Arc::new(Mutex::new(State::default()));
    let mut s = AlertService::spawn(Box::new(Backend {
        state: state.clone(),
        permission: Ok(Permission::Granted),
        send: Err(AlertError::Native),
    }));
    s.submit(AlertMessage::test(false)).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while state.lock().unwrap().sent.is_empty() {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    s.join().unwrap();
    s.invalidate();
    s.poll();
    assert_eq!(s.error, None);
    assert_eq!(s.permission, Permission::Unknown);
}
#[test]
fn successful_delivery_does_not_hide_an_overflow_error_before_user_sees_it() {
    let state = Arc::new(Mutex::new(State::default()));
    let mut s = AlertService::spawn(Box::new(Backend {
        state: state.clone(),
        permission: Ok(Permission::Granted),
        send: Ok(()),
    }));
    s.error = Some(AlertError::QueueFull);
    s.submit(AlertMessage::test(false)).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while state.lock().unwrap().sent.is_empty() {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    s.check().unwrap();
    // Check is an explicit acknowledgement/recheck and may clear the error.
    settle(&mut s, |s| !s.management_pending());
    assert_eq!(s.error, None);
    s.error = Some(AlertError::QueueFull);
    s.submit(AlertMessage::test(false)).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while state.lock().unwrap().sent.len() < 2 {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    // Join ensures the delivery result is published before polling.
    s.join().unwrap();
    s.poll();
    assert_eq!(s.error, Some(AlertError::QueueFull));
}
#[test]
fn slow_ui_survives_many_completed_results_and_receives_overflow_feedback() {
    let state = Arc::new(Mutex::new(State::default()));
    let mut service = AlertService::spawn(Box::new(Backend {
        state: state.clone(),
        permission: Ok(Permission::Granted),
        send: Ok(()),
    }));
    let deadline = Instant::now() + Duration::from_secs(3);
    for _ in 0..128 {
        while let Err(error) = service.submit(AlertMessage::test(false)) {
            assert_eq!(error, AlertError::QueueFull);
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
    }
    while state.lock().unwrap().sent.len() < 128 {
        assert!(Instant::now() < deadline);
        thread::yield_now();
    }
    service.join().unwrap();
    service.poll();
    assert_eq!(service.error, Some(AlertError::QueueFull));
    assert!(service.is_finished());
}
