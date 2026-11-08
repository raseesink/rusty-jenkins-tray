use rusty_jenkins_tray::alerts::{
    ActivationHandle, AlertBackend, AlertError, AlertMessage, AlertService, Permission,
};
use std::sync::{Arc, Mutex};

struct Backend(Arc<Mutex<Option<ActivationHandle>>>);
impl AlertBackend for Backend {
    fn bind_activation(&mut self, handle: ActivationHandle) {
        *self.0.lock().unwrap() = Some(handle);
    }
    fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
        Ok(Permission::Granted)
    }
    fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
        Ok(())
    }
}

#[test]
fn idle_callbacks_coalesce_and_stop_drop_and_ticket_retirement_reject_late_requests() {
    let captured = Arc::new(Mutex::new(None));
    let mut service = AlertService::spawn(Box::new(Backend(captured.clone())));
    let handle = captured.lock().unwrap().clone().unwrap();
    let ticket = handle.ticket();
    assert!(!service.take_activation());
    for _ in 0..1000 {
        assert!(ticket.request());
    }
    assert!(service.take_activation());
    assert!(!service.take_activation());
    ticket.retire();
    assert!(!ticket.request());
    let live = handle.ticket();
    assert!(live.request());
    service.invalidate();
    assert!(
        service.take_activation(),
        "delivery invalidation cannot recall an explicit OS click"
    );
    assert!(live.request());
    service.stop();
    assert!(!service.take_activation());
    assert!(!live.request());
    service.join().unwrap();
    drop(service);
    assert!(!handle.request());
    let captured = Arc::new(Mutex::new(None));
    let service = AlertService::spawn(Box::new(Backend(captured.clone())));
    let handle = captured.lock().unwrap().clone().unwrap();
    drop(service);
    assert!(!handle.request());
}

#[test]
fn stop_rejects_callbacks_while_an_admitted_delivery_is_still_waiting() {
    use std::sync::mpsc;
    struct Held {
        handle: mpsc::Sender<ActivationHandle>,
        started: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl AlertBackend for Held {
        fn bind_activation(&mut self, handle: ActivationHandle) {
            self.handle.send(handle).unwrap();
        }
        fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
            Ok(Permission::Granted)
        }
        fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
            self.started.send(()).unwrap();
            self.release
                .recv_timeout(std::time::Duration::from_secs(3))
                .unwrap();
            Ok(())
        }
    }
    let (capture, captured) = mpsc::channel();
    let (start, started) = mpsc::channel();
    let (release, held) = mpsc::channel();
    let mut service = AlertService::spawn(Box::new(Held {
        handle: capture,
        started: start,
        release: held,
    }));
    let handle = captured.recv().unwrap();
    service.submit(AlertMessage::test(false)).unwrap();
    started
        .recv_timeout(std::time::Duration::from_secs(2))
        .unwrap();
    assert!(handle.request());
    service.stop();
    assert!(!service.take_activation());
    assert!(!handle.request());
    release.send(()).unwrap();
    service.join().unwrap();
    assert!(!handle.request());
}

#[test]
fn backend_teardown_failure_is_reported_after_callbacks_are_closed() {
    struct Fails(Arc<Mutex<Option<ActivationHandle>>>);
    impl AlertBackend for Fails {
        fn bind_activation(&mut self, handle: ActivationHandle) {
            *self.0.lock().unwrap() = Some(handle);
        }
        fn shutdown(&mut self) -> Result<(), AlertError> {
            Err(AlertError::Native)
        }
        fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
            Ok(Permission::Granted)
        }
        fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
            Ok(())
        }
    }
    let captured = Arc::new(Mutex::new(None));
    let mut service = AlertService::spawn(Box::new(Fails(captured.clone())));
    assert_eq!(service.join(), Err(AlertError::Native));
    assert!(!captured.lock().unwrap().as_ref().unwrap().request());
}

#[test]
fn an_unexpected_worker_exit_suppresses_queued_and_later_callback_requests() {
    struct Panics(Arc<Mutex<Option<ActivationHandle>>>);
    impl AlertBackend for Panics {
        fn bind_activation(&mut self, handle: ActivationHandle) {
            *self.0.lock().unwrap() = Some(handle);
        }
        fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
            panic!("fixture backend panic")
        }
        fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
            Ok(())
        }
    }
    let captured = Arc::new(Mutex::new(None));
    let mut service = AlertService::spawn(Box::new(Panics(captured.clone())));
    let handle = captured.lock().unwrap().clone().unwrap();
    assert!(handle.request());
    service.submit(AlertMessage::test(false)).unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while !service.is_finished() {
        assert!(std::time::Instant::now() < until);
        std::thread::yield_now();
    }
    assert!(!service.take_activation());
    assert!(!handle.request());
    service.poll();
    assert_eq!(service.error, Some(AlertError::Worker));
    assert_eq!(service.join(), Err(AlertError::Worker));
}
