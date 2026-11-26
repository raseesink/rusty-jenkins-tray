use rusty_jenkins_tray::{
    BuildResult,
    config::Configuration,
    jenkins::{DiscoveredJob, JobEntry, JobSnapshot, ReadError},
    polling::{
        PollControl, PollError, Poller, SnapshotSource, Worker, WorkerError, next_refresh_delay,
    },
};
use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};

fn snapshot(name: &str, color: &str) -> JobSnapshot {
    serde_json::from_value(
        serde_json::json!({"name":name,"color":color,"queueItem":{"stuck":true}}),
    )
    .unwrap()
}
fn config(paths: &[&str]) -> Configuration {
    let mut c = Configuration::default();
    let base = c.add_server("https://ci.example/jenkins/", "CI").unwrap();
    let jobs: Vec<_> = paths
        .iter()
        .map(|path| DiscoveredJob {
            path: vec![(*path).into()],
            job: JobEntry {
                name: (*path).into(),
                url: format!("{base}{path}"),
                class: None,
                color: Some("blue".into()),
            },
        })
        .collect();
    c.set_selected(&base, &jobs, true).unwrap();
    c
}
struct Script {
    answers: VecDeque<Result<JobSnapshot, PollError>>,
    calls: Vec<String>,
    clock: Arc<AtomicU64>,
    cost: u64,
    cancel_after: Option<(usize, Arc<PollControl>)>,
    batches: usize,
}
impl Script {
    fn new(answers: Vec<Result<JobSnapshot, PollError>>, clock: Arc<AtomicU64>) -> Self {
        Self {
            answers: answers.into(),
            calls: vec![],
            clock,
            cost: 1,
            cancel_after: None,
            batches: 0,
        }
    }
}
impl SnapshotSource for Script {
    fn begin_refresh(&mut self) {
        self.batches += 1;
    }
    fn snapshot(&mut self, _: &str, url: &str) -> Result<JobSnapshot, PollError> {
        self.calls.push(url.into());
        self.clock.fetch_add(self.cost, Ordering::SeqCst);
        if let Some((count, control)) = &self.cancel_after
            && self.calls.len() == *count
        {
            control.cancel();
        }
        self.answers.pop_front().expect("unexpected snapshot read")
    }
}

#[test]
fn selected_jobs_retain_stale_details_recover_and_disappear_when_deselected() {
    let clock = Arc::new(AtomicU64::new(0));
    let now = || Duration::from_secs(clock.load(Ordering::SeqCst));
    let mut poller = Poller::default();
    let control = PollControl::default();
    let settings = config(&["job/a/", "job/b/"]);
    let mut source = Script::new(
        vec![Ok(snapshot("A", "blue_anime")), Ok(snapshot("B", "red"))],
        clock.clone(),
    );
    let first = poller.refresh(&settings, &mut source, &control, &now);
    assert_eq!(
        (first.started_at, first.completed_at),
        (Duration::ZERO, Duration::from_secs(2))
    );
    assert_eq!(first.tray.result, BuildResult::Failed);
    assert!(first.tray.building);
    assert_eq!(
        source.calls,
        vec![
            "https://ci.example/jenkins/job/a/",
            "https://ci.example/jenkins/job/b/"
        ]
    );
    let before = first.jobs.clone();
    let mut source = Script::new(
        vec![
            Err(PollError::Read(ReadError::Http(503))),
            Err(PollError::Read(ReadError::Transport)),
        ],
        clock.clone(),
    );
    let stale = poller.refresh(&settings, &mut source, &control, &now);
    for (key, view) in &stale.jobs {
        assert_eq!(view.snapshot, before[key].snapshot);
        assert_eq!(view.last_success, before[key].last_success);
        assert!(view.error.is_some());
        assert!(!view.status().building);
        assert!(!view.status().stuck);
    }
    assert_eq!(
        stale.jobs.values().next().unwrap().status().result,
        BuildResult::Indeterminate
    );
    assert_eq!(stale.tray.result, BuildResult::Failed);
    let mut source = Script::new(vec![Ok(snapshot("fixed", "green"))], clock.clone());
    let recovered = poller.refresh(&config(&["job/a/"]), &mut source, &control, &now);
    assert_eq!(recovered.jobs.len(), 1);
    assert!(recovered.jobs.values().next().unwrap().error.is_none());
    assert_eq!(recovered.tray.result, BuildResult::Successful);
    assert_eq!(recovered.jobs.values().next().unwrap().path, vec!["job/a/"]);
    let empty = poller.refresh(
        &Configuration::default(),
        &mut Script::new(vec![], clock.clone()),
        &control,
        &now,
    );
    assert!(empty.jobs.is_empty());
    assert_eq!(empty.tray.result, BuildResult::Unknown);
    assert!(!empty.tray.building);
}

#[test]
fn selection_labels_refresh_but_relocated_controllers_do_not_inherit_history() {
    let clock = Arc::new(AtomicU64::new(0));
    let now = || Duration::from_secs(clock.load(Ordering::SeqCst));
    let control = PollControl::default();
    let mut poller = Poller::default();
    let mut settings = config(&["job/a/"]);
    let original = "https://ci.example/jenkins/";
    let mut source = Script::new(vec![Ok(snapshot("original", "red"))], clock.clone());
    let first = poller.refresh(&settings, &mut source, &control, &now);
    settings
        .set_selected(
            original,
            &[DiscoveredJob {
                path: vec!["renamed folder".into(), "renamed job".into()],
                job: JobEntry {
                    name: "renamed job".into(),
                    url: format!("{original}job/a/"),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    let mut source = Script::new(
        vec![Err(PollError::Read(ReadError::Transport))],
        clock.clone(),
    );
    let renamed = poller.refresh(&settings, &mut source, &control, &now);
    let view = renamed.jobs.values().next().unwrap();
    assert_eq!(view.path, ["renamed folder", "renamed job"]);
    assert_eq!(view.snapshot, first.jobs.values().next().unwrap().snapshot);
    let replacement = settings
        .edit_server(original, "https://other.example/new-context/", "New CI")
        .unwrap();
    let mut source = Script::new(vec![Err(PollError::Read(ReadError::Http(401)))], clock);
    let moved = poller.refresh(&settings, &mut source, &control, &|| Duration::from_secs(3));
    let (key, view) = moved.jobs.first_key_value().unwrap();
    assert_eq!(key.controller, replacement);
    assert_eq!(source.calls, [format!("{replacement}job/a/")]);
    assert!(view.snapshot.is_none());
    assert!(view.last_success.is_none());
    assert_eq!(view.error, Some(PollError::Read(ReadError::Http(401))));
    assert_eq!(moved.tray.result, BuildResult::Indeterminate);
}

#[test]
fn cancellation_rolls_back_the_entire_staged_batch_and_retains_last_success() {
    let clock = Arc::new(AtomicU64::new(0));
    let now = || Duration::from_secs(clock.load(Ordering::SeqCst));
    let mut poller = Poller::default();
    let control = Arc::new(PollControl::default());
    let settings = config(&["job/a/", "job/b/", "job/c/"]);
    let mut initial = Script::new(
        vec![
            Ok(snapshot("old-a", "blue")),
            Ok(snapshot("old-b", "blue")),
            Ok(snapshot("old-c", "blue")),
        ],
        clock.clone(),
    );
    let previous = poller.refresh(&settings, &mut initial, &control, &now);
    let mut interrupted = Script::new(
        vec![Ok(snapshot("new-a", "red")), Ok(snapshot("new-b", "red"))],
        clock.clone(),
    );
    interrupted.cancel_after = Some((2, control.clone()));
    let cancelled = poller.refresh(&settings, &mut interrupted, &control, &now);
    assert!(cancelled.cancelled);
    assert_eq!(interrupted.calls.len(), 2);
    for (key, view) in &cancelled.jobs {
        assert_eq!(view.snapshot, previous.jobs[key].snapshot);
        assert_eq!(view.last_success, previous.jobs[key].last_success);
        assert_eq!(view.error, Some(PollError::Cancelled));
    }
    assert_eq!(cancelled.tray.result, BuildResult::Indeterminate);
}

#[test]
fn cancellation_before_a_batch_and_stop_do_not_issue_job_requests() {
    for stopping in [false, true] {
        let mut poller = Poller::default();
        let control = PollControl::default();
        if stopping {
            control.stop();
        } else {
            control.cancel();
        }
        let clock = Arc::new(AtomicU64::new(0));
        let mut source = Script::new(vec![], clock);
        let report = poller.refresh(&config(&["job/a/"]), &mut source, &control, &|| {
            Duration::ZERO
        });
        assert!(report.cancelled);
        assert!(source.calls.is_empty());
        assert!(report.jobs.values().next().unwrap().snapshot.is_none());
        assert_eq!(report.tray.result, BuildResult::Indeterminate);
    }
}

#[test]
fn scheduling_is_relative_to_completion_and_saturates_safely() {
    assert_eq!(
        next_refresh_delay(
            Duration::from_secs(60),
            Duration::from_secs(60),
            Duration::from_secs(15)
        ),
        Duration::from_secs(15)
    );
    assert_eq!(
        next_refresh_delay(
            Duration::from_secs(60),
            Duration::from_secs(65),
            Duration::from_secs(15)
        ),
        Duration::from_secs(10)
    );
    assert_eq!(
        next_refresh_delay(
            Duration::from_secs(60),
            Duration::from_secs(99),
            Duration::from_secs(15)
        ),
        Duration::ZERO
    );
    assert_eq!(
        next_refresh_delay(Duration::MAX, Duration::MAX, Duration::from_secs(15)),
        Duration::ZERO
    );
}

struct Gated {
    started: Sender<String>,
    release: Receiver<()>,
}
impl SnapshotSource for Gated {
    fn begin_refresh(&mut self) {}
    fn snapshot(&mut self, _: &str, url: &str) -> Result<JobSnapshot, PollError> {
        self.started.send(url.into()).unwrap();
        self.release.recv_timeout(Duration::from_secs(3)).unwrap();
        Ok(snapshot(url, "blue"))
    }
}
fn gated(
    paths: &[&str],
) -> (
    Worker,
    Receiver<rusty_jenkins_tray::polling::WorkerUpdate>,
    Receiver<String>,
    Sender<()>,
) {
    let (started, starts) = mpsc::channel();
    let (release, releases) = mpsc::channel();
    let (worker, events) = Worker::spawn(
        config(paths),
        Box::new(Gated {
            started,
            release: releases,
        }),
    );
    (worker, events, starts, release)
}

#[test]
fn worker_coalesces_requests_without_overlap_and_keeps_selection_ids() {
    let (mut worker, events, started, release) = gated(&["job/initial/"]);
    assert!(
        started
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .contains("initial")
    );
    assert!(!worker.is_finished());
    let skipped = worker.refresh(config(&["job/skipped/"])).unwrap();
    let latest = worker.refresh(config(&["job/latest/"])).unwrap();
    assert_ne!(skipped, latest);
    assert!(started.try_recv().is_err());
    release.send(()).unwrap();
    assert_eq!(
        events
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .request_id,
        0
    );
    assert!(
        started
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .contains("latest")
    );
    release.send(()).unwrap();
    let update = events.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(update.request_id, latest);
    assert_eq!(update.report.jobs.len(), 1);
    worker.cancel();
    let empty_id = worker.refresh(Configuration::default()).unwrap();
    let empty = events.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(empty.request_id, empty_id);
    assert!(!empty.report.cancelled);
    assert!(empty.report.jobs.is_empty());
    worker.shutdown().unwrap();
    worker.shutdown().unwrap();
    assert!(worker.is_finished());
    assert_eq!(
        worker.refresh(Configuration::default()),
        Err(WorkerError::Closed)
    );
}

#[test]
fn worker_cancellation_discards_inflight_and_shutdown_suppresses_reports() {
    let (mut worker, events, started, release) = gated(&["job/a/", "job/b/"]);
    started.recv_timeout(Duration::from_secs(3)).unwrap();
    worker.cancel();
    release.send(()).unwrap();
    assert!(
        events
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .report
            .cancelled
    );
    assert!(started.try_recv().is_err());
    worker.shutdown().unwrap();
    let (mut worker, events, started, release) = gated(&["job/a/"]);
    started.recv_timeout(Duration::from_secs(3)).unwrap();
    worker.request_stop();
    release.send(()).unwrap();
    worker.shutdown().unwrap();
    assert!(events.recv_timeout(Duration::from_secs(1)).is_err());
}

#[test]
fn dropped_consumers_stop_workers_and_dropping_idle_handles_joins() {
    let clock = Arc::new(AtomicU64::new(0));
    let (mut worker, events) = Worker::spawn(
        Configuration::default(),
        Box::new(Script::new(vec![], clock.clone())),
    );
    events.recv_timeout(Duration::from_secs(3)).unwrap();
    drop(events);
    worker.refresh(Configuration::default()).unwrap();
    let until = Instant::now() + Duration::from_secs(3);
    while !worker.is_finished() {
        assert!(Instant::now() < until);
        thread::yield_now();
    }
    assert_eq!(
        worker.refresh(Configuration::default()),
        Err(WorkerError::Closed)
    );
    worker.shutdown().unwrap();
    let (worker, events) = Worker::spawn(
        Configuration::default(),
        Box::new(Script::new(vec![], clock)),
    );
    events.recv_timeout(Duration::from_secs(3)).unwrap();
    drop(worker);
    assert!(events.recv_timeout(Duration::from_secs(1)).is_err());
}

struct Panicking;
impl SnapshotSource for Panicking {
    fn begin_refresh(&mut self) {
        panic!("test worker failure");
    }
    fn snapshot(&mut self, _: &str, _: &str) -> Result<JobSnapshot, PollError> {
        unreachable!()
    }
}
#[test]
fn worker_panics_are_reported_without_the_panic_payload() {
    let (mut worker, events) = Worker::spawn(Configuration::default(), Box::new(Panicking));
    assert!(events.recv_timeout(Duration::from_secs(3)).is_err());
    assert_eq!(worker.shutdown(), Err(WorkerError::Panicked));
}

#[test]
fn real_worker_timer_waits_fifteen_seconds_after_completion() {
    let clock = Arc::new(AtomicU64::new(0));
    let source = Script::new(
        vec![
            Ok(snapshot("first", "blue")),
            Ok(snapshot("second", "yellow")),
        ],
        clock,
    );
    let before = time::OffsetDateTime::now_utc();
    let (mut worker, events) = Worker::spawn(config(&["job/a/"]), Box::new(source));
    let first = events.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!((before..=time::OffsetDateTime::now_utc()).contains(&first.checked_at));
    let second = events.recv_timeout(Duration::from_secs(20)).unwrap();
    assert_eq!((first.request_id, second.request_id), (0, 0));
    assert!(second.report.started_at >= first.report.completed_at + Duration::from_secs(15));
    assert_eq!(second.report.tray.result, BuildResult::Unstable);
    worker.shutdown().unwrap();
}

#[test]
fn changed_interval_wakes_idle_worker_and_repeats_after_new_completion_delay() {
    let source = Script::new(
        vec![
            Ok(snapshot("first", "blue")),
            Ok(snapshot("second", "blue")),
            Ok(snapshot("third", "yellow")),
        ],
        Arc::new(AtomicU64::new(0)),
    );
    let mut configuration = config(&["job/a/"]);
    configuration
        .set_refresh_interval_seconds(1_000_000)
        .unwrap();
    let (mut worker, events) = Worker::spawn(configuration.clone(), Box::new(source));
    let first = events.recv_timeout(Duration::from_secs(3)).unwrap();
    configuration.set_refresh_interval_seconds(1).unwrap();
    let id = worker.refresh(configuration).unwrap();
    let second = events.recv_timeout(Duration::from_secs(3)).unwrap();
    let third = events.recv_timeout(Duration::from_secs(4)).unwrap();
    assert_eq!(first.request_id, 0);
    assert_eq!((second.request_id, third.request_id), (id, id));
    assert!(second.report.started_at - first.report.completed_at < Duration::from_secs(3));
    assert!(third.report.started_at >= second.report.completed_at + Duration::from_secs(1));
    assert_eq!(third.report.tray.result, BuildResult::Unstable);
    worker.shutdown().unwrap();
}
