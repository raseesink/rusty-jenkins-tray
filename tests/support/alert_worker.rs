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

#[test]
fn automatic_sound_failure_remains_visible_alongside_banner_denial() {
    let mut service = AlertService::spawn(Box::new(Fixture));
    let mut mailbox = service.control.results.lock().unwrap();
    for playback in [Some(Playback::Automatic(Err(SoundError::Playback))), None] {
        let is_banner = playback.is_none();
        mailbox.push(Update {
            epoch: Some(0),
            permission: is_banner.then_some(Permission::Denied),
            error: is_banner.then_some(AlertError::Permission),
            management: false,
            playback,
        });
    }
    drop(mailbox);
    service.poll();
    assert_eq!(service.error, Some(AlertError::Permission));
    assert_eq!(service.permission, Permission::Denied);
    assert_eq!(service.sound_error, Some(SoundError::Playback));
}

#[test]
fn automatic_sound_queued_for_an_old_epoch_does_not_run() {
    let (tx, rx) = mpsc::channel();
    for epoch in [0, 1] {
        tx.send(Some(Request {
            epoch,
            command: Command::Play("relative.wav".into()),
        }))
        .unwrap();
    }
    drop(tx);
    let control = Arc::new(Control::default());
    control.epoch.store(1, Ordering::Release);
    work(Box::new(Fixture), rx, control.clone()).unwrap();
    let updates = &control.results.lock().unwrap().updates;
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].epoch, Some(1));
    assert!(matches!(
        updates[0].playback,
        Some(Playback::Automatic(Err(SoundError::Path)))
    ));
}
