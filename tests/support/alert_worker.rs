use super::*;
#[test]
fn result_backlog_is_bounded_without_losing_permission_completion() {
    let mut mailbox = Mailbox::default();
    mailbox.push(Update {
        epoch: None,
        permission: Some(Permission::Granted),
        error: None,
        management: true,
        playback: None,
    });
    for _ in 0..1000 {
        mailbox.push(Update {
            epoch: Some(0),
            permission: Some(Permission::Granted),
            error: None,
            management: false,
            playback: None,
        });
    }
    assert_eq!(mailbox.updates.len(), QUEUE_CAPACITY);
    assert!(mailbox.overflow);
    assert!(mailbox.updates.front().unwrap().management);
    let mut service = AlertService::spawn(Box::new(Fixture));
    *service.control.results.lock().unwrap() = mailbox;
    service.management_pending = true;
    service.poll();
    assert!(!service.management_pending());
    assert_eq!(service.error, Some(AlertError::QueueFull));
}
struct Fixture;
impl AlertBackend for Fixture {
    fn permission(&mut self, _: bool) -> Result<Permission, AlertError> {
        Ok(Permission::Granted)
    }
    fn send(&mut self, _: &AlertMessage) -> Result<(), AlertError> {
        Ok(())
    }
}
