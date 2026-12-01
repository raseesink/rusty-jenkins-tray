use super::*;

#[test]
fn stalled_writer_coalesces_failure_runs_without_losing_pending_evidence() {
    let (sender, receiver) = mpsc::channel();
    let pending = Arc::new(AtomicBool::new(false));
    let mut recorder = RuntimeRecorder(Some(ActiveRecorder {
        sender,
        read_failure_pending: Arc::clone(&pending),
        read_failure_active: false,
    }));

    recorder.record_report(2, 1, false);
    recorder.record_report(2, 0, false);
    recorder.record(RuntimeFailure::Worker);
    for _ in 0..100 {
        recorder.record_report(2, 2, false);
        recorder.record_report(2, 0, false);
    }
    recorder.record(RuntimeFailure::Tray);

    assert!(matches!(
        receiver.try_recv(),
        Ok(RuntimeMessage::MonitoringReadFailed)
    ));
    assert!(matches!(
        receiver.try_recv(),
        Ok(RuntimeMessage::Failure(RuntimeFailure::Worker))
    ));
    assert!(matches!(
        receiver.try_recv(),
        Ok(RuntimeMessage::Failure(RuntimeFailure::Tray))
    ));
    assert!(matches!(
        receiver.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));
}
