use rusty_jenkins_tray::{
    config::Configuration,
    desktop::builds::{AbortTarget, BuildActions, BuildError, BuildOperation, BuildSource},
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
    let view=JobView{path:vec!["team".into()],snapshot:Some(serde_json::from_value(serde_json::json!({"name":"main","color":"blue_anime","lastBuild":{"number":42,"building":true}})).unwrap()),last_success:Some(Duration::ZERO),error:None};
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
fn eligibility_requires_an_explicit_positive_running_build_in_a_usable_report() {
    let (_, key, report) = config();
    let target = AbortTarget::observed(&report, &key).unwrap();
    assert_eq!(target.key(), &key);
    assert_eq!(target.number(), 42);
    let mut r = report.clone();
    r.cancelled = true;
    assert!(AbortTarget::observed(&r, &key).is_none());
    let mut r = report.clone();
    r.jobs.clear();
    assert!(AbortTarget::observed(&r, &key).is_none());
    let mut r = report.clone();
    r.jobs.get_mut(&key).unwrap().error = Some(PollError::Read(ReadError::Transport));
    assert!(AbortTarget::observed(&r, &key).is_none());
    let mut r = report.clone();
    r.jobs.get_mut(&key).unwrap().snapshot = None;
    assert!(AbortTarget::observed(&r, &key).is_none());
    for last in [
        serde_json::Value::Null,
        serde_json::json!({"number":0,"building":true}),
        serde_json::json!({"number":42,"building":false}),
        serde_json::json!({"number":42}),
    ] {
        let mut r = report.clone();
        r.jobs.get_mut(&key).unwrap().snapshot = Some(
            serde_json::from_value(
                serde_json::json!({"name":"main","color":"red_anime","lastBuild":last}),
            )
            .unwrap(),
        );
        assert!(AbortTarget::observed(&r, &key).is_none());
    }
}
struct Backend {
    entered: mpsc::Sender<(JobKey, u64)>,
    wait: Mutex<mpsc::Receiver<()>>,
    panic: bool,
}
impl BuildSource for Backend {
    fn cancel_queue(
        &self,
        key: &JobKey,
        id: u64,
    ) -> Result<(), rusty_jenkins_tray::desktop::builds::BuildError> {
        self.abort(key, id)
    }
    fn trigger(&self, _: &JobKey) -> Result<(), BuildError> {
        Err(BuildError::InvalidJob)
    }
    fn abort(&self, key: &JobKey, number: u64) -> Result<(), BuildError> {
        self.entered.send((key.clone(), number)).unwrap();
        self.wait
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        if self.panic {
            panic!("fixture abort failure")
        };
        Ok(())
    }
}
#[test]
fn abort_captures_number_shares_admission_and_finishes_after_configuration_and_shutdown_changes() {
    for panic in [false, true] {
        let (mut c, key, report) = config();
        let target = AbortTarget::observed(&report, &key).unwrap();
        let (entered, started) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let mut actions = BuildActions::new(Arc::new(Backend {
            entered,
            wait: Mutex::new(wait),
            panic,
        }));
        actions.request_abort(target.clone(), &c).unwrap();
        assert_eq!(
            started.recv_timeout(Duration::from_secs(2)).unwrap(),
            (key.clone(), 42)
        );
        assert_eq!(actions.pending_operation(), Some(BuildOperation::Abort(42)));
        assert_eq!(actions.request(key.clone(), &c), Err(BuildError::Busy));
        assert_eq!(
            actions.request_abort(target.clone(), &c),
            Err(BuildError::Busy)
        );
        assert!(!actions.poll());
        c.remove_server(&key.controller).unwrap();
        actions.stop();
        assert!(!actions.is_finished());
        assert_eq!(
            actions.request_abort(target.clone(), &c),
            Err(BuildError::Stopped)
        );
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !actions.is_finished() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert_eq!(actions.poll(), !panic);
        assert_eq!(actions.last_operation, Some(BuildOperation::Abort(42)));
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
            other.request_abort(target, &c),
            Err(BuildError::NotSelected)
        );
    }
}
