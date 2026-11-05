use super::*;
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
            })
            .unwrap();
        if mode != 0 {
            commands
                .send(Request {
                    id: 2,
                    controller: "latest".into(),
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
