use rusty_jenkins_tray::{
    config::Configuration,
    desktop::builds::{BuildActions, BuildError, BuildOperation, BuildSource, QueueTarget},
    jenkins::ReadError,
    polling::{JobKey, JobView, PollError, PollReport},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};
fn config() -> (Configuration, JobKey, PollReport) {
    let mut c = Configuration::default();
    let controller = c.add_server("https://ci.example/jenkins/", "CI").unwrap();
    let job=serde_json::from_value(serde_json::json!({"name":"main","url":format!("{controller}job/team/job/main%2Ffeature/")})).unwrap();
    c.set_selected(
        &controller,
        &[rusty_jenkins_tray::jenkins::DiscoveredJob {
            path: vec!["team".into(), "main/feature".into()],
            job,
        }],
        true,
    )
    .unwrap();
    let key = JobKey {
        controller,
        relative_url: "job/team/job/main%2Ffeature/".into(),
    };
    let view=JobView{path:vec!["team".into()],snapshot:Some(serde_json::from_value(serde_json::json!({"name":"main","color":"blue_anime","queueItem":{"id":42},"lastBuild":{"number":42,"building":true}})).unwrap()),last_success:Some(Duration::ZERO),error:None};
    let report = PollReport {
        jobs: BTreeMap::from([(key.clone(), view)]),
        started_at: Duration::ZERO,
        completed_at: Duration::from_secs(1),
        cancelled: false,
        tray: rusty_jenkins_tray::aggregate([]),
    };
    (c, key, report)
}
#[test]
fn queue_eligibility_requires_an_explicit_supported_identity_in_a_usable_report() {
    let (_, key, report) = config();
    let target = QueueTarget::observed(&report, &key).unwrap();
    assert_eq!(target.key(), &key);
    assert_eq!(target.id(), 42);
    let mut r = report.clone();
    r.cancelled = true;
    assert!(QueueTarget::observed(&r, &key).is_none());
    let mut r = report.clone();
    r.jobs.clear();
    assert!(QueueTarget::observed(&r, &key).is_none());
    let mut r = report.clone();
    r.jobs.get_mut(&key).unwrap().error = Some(PollError::Read(ReadError::Transport));
    assert!(QueueTarget::observed(&r, &key).is_none());
    let mut r = report.clone();
    r.jobs.get_mut(&key).unwrap().snapshot = None;
    assert!(QueueTarget::observed(&r, &key).is_none());
    for queue in [
        serde_json::Value::Null,
        serde_json::json!({}),
        serde_json::json!({"id":0}),
        serde_json::json!({"id":u64::MAX}),
        serde_json::json!({"id":i64::MAX as u64 + 1}),
    ] {
        let mut r = report.clone();
        r.jobs.get_mut(&key).unwrap().snapshot = Some(
            serde_json::from_value(
                serde_json::json!({"name":"main","color":"red_anime","queueItem":queue}),
            )
            .unwrap(),
        );
        assert!(QueueTarget::observed(&r, &key).is_none());
    }
    for id in [1, 9_007_199_254_740_993, i64::MAX as u64] {
        for stuck in [false, true] {
            let mut r = report.clone();
            r.jobs.get_mut(&key).unwrap().snapshot = Some(serde_json::from_value(
                serde_json::json!({"name":"main","color":"red","queueItem":{"id":id,"stuck":stuck}})
            ).unwrap());
            assert_eq!(QueueTarget::observed(&r, &key).unwrap().id(), id);
        }
    }
}
struct Backend {
    entered: mpsc::Sender<(JobKey, u64)>,
    wait: Mutex<mpsc::Receiver<()>>,
    panic: bool,
}
impl BuildSource for Backend {
    fn abort(&self, _: &JobKey, _: u64) -> Result<(), BuildError> {
        panic!("queue must not abort")
    }
    fn trigger(&self, _: &JobKey) -> Result<(), BuildError> {
        Err(BuildError::InvalidJob)
    }
    fn cancel_queue(&self, key: &JobKey, number: u64) -> Result<(), BuildError> {
        self.entered.send((key.clone(), number)).unwrap();
        self.wait
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        if self.panic {
            panic!("fixture queue cancellation failure")
        };
        Ok(())
    }
}
#[test]
fn queue_cancellation_captures_id_shares_admission_and_finishes_after_selection_and_shutdown_changes()
 {
    for panic in [false, true] {
        let (mut c, key, report) = config();
        let target = QueueTarget::observed(&report, &key).unwrap();
        let (entered, started) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let mut actions = BuildActions::new(Arc::new(Backend {
            entered,
            wait: Mutex::new(wait),
            panic,
        }));
        actions.request_cancel_queue(target.clone(), &c).unwrap();
        assert_eq!(
            started.recv_timeout(Duration::from_secs(2)).unwrap(),
            (key.clone(), 42)
        );
        assert_eq!(
            actions.pending_operation(),
            Some(BuildOperation::CancelQueue(42))
        );
        assert_eq!(actions.request(key.clone(), &c), Err(BuildError::Busy));
        assert_eq!(
            actions.request_cancel_queue(target.clone(), &c),
            Err(BuildError::Busy)
        );
        assert!(!actions.poll());
        c.remove_server(&key.controller).unwrap();
        actions.stop();
        assert!(!actions.is_finished());
        assert_eq!(
            actions.request_cancel_queue(target.clone(), &c),
            Err(BuildError::Stopped)
        );
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !actions.is_finished() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert_eq!(actions.poll(), !panic);
        assert_eq!(
            actions.last_operation,
            Some(BuildOperation::CancelQueue(42))
        );
        assert_eq!(
            actions.last,
            Some((
                key.clone(),
                if panic {
                    Err(BuildError::Worker)
                } else {
                    Ok(())
                }
            ))
        );
        actions.join();
        let (entered, _) = mpsc::channel();
        let (_, wait) = mpsc::channel();
        let mut other = BuildActions::new(Arc::new(Backend {
            entered,
            wait: Mutex::new(wait),
            panic: false,
        }));
        assert_eq!(
            other.request_cancel_queue(target, &c),
            Err(BuildError::NotSelected)
        );
    }
}
