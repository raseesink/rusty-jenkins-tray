use super::*;
#[test]
fn live_request_then_stopped_admission_preserves_closed_error() {
    let (mut worker, updates) = DiscoveryWorker::spawn(Box::new(Source { control: None }));
    let id = worker.request("https://fixture.invalid/").unwrap();
    assert_eq!(updates.recv_timeout(Duration::from_secs(3)).unwrap().id, id);
    worker.stop();
    assert_eq!(
        worker.request("https://fixture.invalid/"),
        Err(WorkerError::Closed)
    );
    worker.join().unwrap();
}
#[test]
fn closed_command_receiver_rejects_a_request_without_false_admission() {
    let (commands, requests) = mpsc::channel();
    drop(requests);
    let worker = DiscoveryWorker {
        commands,
        control: Arc::new(Control::default()),
        thread: None,
    };
    assert_eq!(
        worker.request("https://fixture.invalid/"),
        Err(WorkerError::Closed)
    );
}
#[test]
fn worker_exit_closes_admission_before_source_destruction_even_on_panic() {
    struct Source {
        control: Arc<Control>,
        observed: Arc<AtomicBool>,
        panic: bool,
    }
    impl DiscoverySource for Source {
        fn discover(
            &mut self,
            _: &str,
            _: &dyn Fn() -> bool,
        ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
            assert!(!self.control.stop.load(Ordering::Acquire));
            if self.panic {
                panic!("fixture worker failure");
            }
            Ok(vec![])
        }
    }
    impl Drop for Source {
        fn drop(&mut self) {
            self.observed
                .store(self.control.stop.load(Ordering::Acquire), Ordering::Release);
        }
    }
    for panic in [false, true] {
        let control = Arc::new(Control::default());
        let observed = Arc::new(AtomicBool::new(false));
        let (commands, requests) = mpsc::channel();
        commands
            .send(Request {
                id: 0,
                controller: "https://fixture.invalid/".into(),
                certificate: None,
            })
            .unwrap();
        drop(commands);
        let (publish, updates) = mpsc::channel();
        drop(updates);
        let source = Box::new(Source {
            control: control.clone(),
            observed: observed.clone(),
            panic,
        });
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            work(source, requests, publish, control.clone())
        }));
        assert_eq!(result.is_err(), panic);
        assert!(
            observed.load(Ordering::Acquire),
            "source teardown must observe closed admission"
        );
        assert!(control.stop.load(Ordering::Acquire));
    }
}
struct Source {
    control: Option<Arc<Control>>,
}
impl DiscoverySource for Source {
    fn discover(
        &mut self,
        _: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        assert!(!cancelled());
        if let Some(control) = &self.control {
            control.revision.fetch_add(1, Ordering::AcqRel);
        }
        Ok(vec![])
    }
}
#[test]
fn queued_cancellation_stop_consumer_closure_and_coalescing_are_explicit() {
    for mode in 0..5 {
        let (commands, requests) = mpsc::channel();
        let (publish, updates) = mpsc::channel();
        let control = Arc::new(Control::default());
        control.revision.store(2, Ordering::Release);
        commands
            .send(Request {
                id: 1,
                controller: "old".into(),
                certificate: None,
            })
            .unwrap();
        if mode != 0 {
            commands
                .send(Request {
                    id: 2,
                    controller: "latest".into(),
                    certificate: None,
                })
                .unwrap();
        }
        drop(commands);
        if mode == 1 {
            control.stop.store(true, Ordering::Release);
        }
        let source = Source {
            control: (mode == 2).then(|| control.clone()),
        };
        if mode == 3 {
            drop(updates);
            work(Box::new(source), requests, publish, control);
        } else {
            work(Box::new(source), requests, publish, control);
            let messages: Vec<_> = updates.try_iter().collect();
            assert_eq!(messages.len(), usize::from(mode == 4));
            if let Some(message) = messages.first() {
                assert_eq!(message.controller, "latest");
            }
        }
    }
}
