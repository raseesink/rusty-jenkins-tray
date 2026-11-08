use super::*;
use rusty_jenkins_tray::alerts::{
    ActivationHandle, AlertBackend, AlertError, AlertMessage, AlertService, Permission,
};

struct CallbackBackend(std::sync::mpsc::Sender<ActivationHandle>);
impl AlertBackend for CallbackBackend {
    fn bind_activation(&mut self, handle: ActivationHandle) {
        self.0.send(handle).unwrap();
    }
    fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
        Ok(Permission::Granted)
    }
    fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
        Ok(())
    }
}

#[test]
fn explicit_activation_reveals_its_session_without_delivery_enabled_and_quit_wins() {
    let (mut desktop, monitor, tray) = setup(config());
    let (send, receive) = std::sync::mpsc::channel();
    desktop.alerts = Some(AlertService::spawn(Box::new(CallbackBackend(send))));
    let handle = receive.recv_timeout(Duration::from_secs(2)).unwrap();
    let ctx = egui::Context::default();
    monitor.borrow_mut().updates.push(update(0));
    desktop.tick(&ctx, 0);
    desktop.search = "Retained".into();
    desktop.action(Action::About, &ctx);
    desktop.visible = false;
    let report = desktop.report.clone();
    let activity = desktop.activity.clone();
    assert!(!desktop.configuration.delivery().enabled);
    assert!(handle.request());
    desktop.tick(&ctx, 125);
    assert!(desktop.visible);
    assert_eq!(desktop.report, report);
    assert_eq!(desktop.activity, activity);
    assert_eq!(desktop.search, "Retained");
    assert_eq!(monitor.borrow().refreshes, 0);
    let h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    assert!(h.query_by_label("Session diagnostics").is_some());
    let mut desktop = h.into_state();
    desktop.action(Action::Hide, &ctx);
    desktop.tick(&ctx, 250);
    assert!(!desktop.visible, "activation is consumed only once");
    assert!(handle.request());
    tray.borrow_mut().actions.push(Action::Quit);
    desktop.tick(&ctx, 375);
    assert!(!desktop.visible);
    assert!(!handle.request());
}

#[test]
fn activation_preserves_an_admitted_build_identity_without_requesting_refresh() {
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let (send, receive) = std::sync::mpsc::channel();
    h.state_mut().alerts = Some(AlertService::spawn(Box::new(CallbackBackend(send))));
    let handle = receive.recv_timeout(Duration::from_secs(2)).unwrap();
    let key = update(0).report.jobs.pop_first().unwrap().0;
    h.state_mut().request_build(key.clone()).unwrap();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    let ctx = egui::Context::default();
    h.state_mut().action(Action::Hide, &ctx);
    assert!(handle.request());
    h.state_mut().tick(&ctx, 0);
    assert!(h.state().visible);
    assert_eq!(h.state().builds.as_ref().unwrap().pending_key(), Some(&key));
    assert_eq!(monitor.borrow().refreshes, 0);
    release.send(()).unwrap();
    let until = std::time::Instant::now() + Duration::from_secs(2);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < until);
        h.state_mut().tick(&ctx, 125);
        std::thread::yield_now();
    }
}
