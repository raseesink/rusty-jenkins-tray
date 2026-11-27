use rusty_jenkins_tray::{
    BuildResult, BuildStatus, aggregate,
    config::Configuration,
    jenkins::{DiscoveredJob, JobEntry, JobSnapshot, ReadError},
    notifications::{NotificationKind as Kind, NotificationSettings, NotificationState},
    polling::{JobKey, JobView, PollControl, PollError, PollReport, Poller, SnapshotSource},
};
use std::{collections::BTreeMap, time::Duration};

fn key(controller: &str) -> JobKey {
    JobKey {
        controller: controller.into(),
        relative_url: "job/a/".into(),
    }
}
fn job(number: u64, result: &str, running: bool) -> JobView {
    let color = match result {
        "SUCCESS" => "blue",
        "UNSTABLE" => "yellow",
        "FAILURE" => "red",
        "ABORTED" => "aborted",
        _ => "notbuilt",
    };
    JobView {
        path: vec!["Folder".into(), "A".into()],
        snapshot: Some(serde_json::from_value(serde_json::json!({
            "name":"A", "color":if running { format!("{color}_anime") } else {color.into()},
            "lastBuild":{"number":number,"result":if running {None} else {Some(result)},"building":running}
        })).unwrap()),
        last_success: Some(Duration::from_secs(number)), error: None,
    }
}
fn report(views: Vec<(JobKey, JobView)>) -> PollReport {
    let jobs: BTreeMap<_, _> = views.into_iter().collect();
    PollReport {
        started_at: Duration::ZERO,
        completed_at: Duration::ZERO,
        cancelled: false,
        tray: aggregate(jobs.values().map(JobView::status)),
        jobs,
    }
}
fn one(view: JobView) -> PollReport {
    report(vec![(key("https://ci.example/"), view)])
}
fn feed(state: &mut NotificationState, view: JobView) -> Vec<Kind> {
    state
        .observe(&one(view), &NotificationSettings::default())
        .into_iter()
        .map(|n| n.kind)
        .collect()
}

#[test]
fn opt_in_unstable_classification_uses_raw_history_without_replay() {
    let mut state = NotificationState::default();
    let separate = NotificationSettings::default();
    let grouped: NotificationSettings = serde_json::from_value(serde_json::json!({
        "enabled": true, "muted": [], "treat_unstable_as_failed": true
    }))
    .unwrap();
    let first = one(job(1, "FAILURE", false));
    assert!(state.observe(&first, &separate).is_empty());
    assert!(state.observe(&first, &grouped).is_empty());
    for (number, raw, result, kind) in [
        (2, "UNSTABLE", BuildResult::Unstable, Kind::StillFailing),
        (3, "FAILURE", BuildResult::Failed, Kind::StillFailing),
        (4, "UNSTABLE", BuildResult::Unstable, Kind::StillFailing),
    ] {
        let observation = one(job(number, raw, false));
        let events = state.observe(&observation, &grouped);
        assert_eq!((events[0].kind, events[0].result), (kind, result));
        assert_eq!(state.tray().result, result);
    }
    assert!(
        state
            .observe(&one(job(4, "UNSTABLE", false)), &separate)
            .is_empty()
    );
    let events = state.observe(&one(job(5, "UNSTABLE", false)), &separate);
    assert_eq!(events[0].kind, Kind::StillUnstable);
    let mut muted = grouped;
    muted.muted.insert(Kind::StillFailing);
    assert!(
        state
            .observe(&one(job(6, "FAILURE", false)), &muted)
            .is_empty()
    );
}

#[test]
fn all_terminal_transitions_have_exact_categories_and_owned_identity() {
    for (previous, expected) in [
        (
            "SUCCESS",
            [
                Kind::Successful,
                Kind::Regressed,
                Kind::Regressed,
                Kind::Aborted,
            ],
        ),
        (
            "UNSTABLE",
            [
                Kind::Fixed,
                Kind::StillUnstable,
                Kind::Regressed,
                Kind::Aborted,
            ],
        ),
        (
            "FAILURE",
            [
                Kind::Fixed,
                Kind::Improved,
                Kind::StillFailing,
                Kind::Aborted,
            ],
        ),
        (
            "ABORTED",
            [
                Kind::Successful,
                Kind::Regressed,
                Kind::Regressed,
                Kind::Aborted,
            ],
        ),
    ] {
        for ((current, result), expected) in [
            ("SUCCESS", BuildResult::Successful),
            ("UNSTABLE", BuildResult::Unstable),
            ("FAILURE", BuildResult::Failed),
            ("ABORTED", BuildResult::Aborted),
        ]
        .into_iter()
        .zip(expected)
        {
            let mut state = NotificationState::default();
            assert!(feed(&mut state, job(1, previous, false)).is_empty());
            let update = one(job(2, current, false));
            let events = state.observe(&update, &NotificationSettings::default());
            assert_eq!(events.len(), 1);
            let event = &events[0];
            assert_eq!(
                (event.kind, event.build_number, event.result),
                (expected, 2, result)
            );
            assert_eq!(event.key, key("https://ci.example/"));
            assert_eq!(event.path, ["Folder", "A"]);
            assert!(
                state
                    .observe(&update, &NotificationSettings::default())
                    .is_empty()
            );
        }
    }
}

#[test]
fn starts_and_completions_are_distinct_and_keep_last_completed_result() {
    let mut state = NotificationState::default();
    assert!(feed(&mut state, job(1, "FAILURE", false)).is_empty());
    assert_eq!(feed(&mut state, job(2, "FAILURE", true)), [Kind::Started]);
    assert!(feed(&mut state, job(2, "FAILURE", true)).is_empty());
    assert_eq!(feed(&mut state, job(2, "SUCCESS", false)), [Kind::Fixed]);
    assert!(feed(&mut state, job(2, "SUCCESS", true)).is_empty());
    assert!(feed(&mut state, job(1, "FAILURE", false)).is_empty());
    assert_eq!(
        feed(&mut state, job(4, "FAILURE", false)),
        [Kind::Regressed]
    );
    let mut initially_running = NotificationState::default();
    assert!(feed(&mut initially_running, job(10, "SUCCESS", true)).is_empty());
    assert_eq!(
        feed(&mut initially_running, job(10, "FAILURE", false)),
        [Kind::Regressed]
    );
}

#[test]
fn missing_unknown_stale_and_cancelled_data_do_not_invent_events() {
    let mut state = NotificationState::default();
    let mut missing = job(1, "SUCCESS", false);
    missing.snapshot = None;
    assert!(feed(&mut state, missing.clone()).is_empty());
    missing.snapshot = job(1, "SUCCESS", false).snapshot;
    missing.snapshot.as_mut().unwrap().last_build = None;
    assert!(feed(&mut state, missing).is_empty());
    assert_eq!(
        feed(&mut state, job(2, "FAILURE", false)),
        [Kind::Regressed]
    );
    assert!(feed(&mut state, job(3, "NOT_BUILT", false)).is_empty());
    assert!(feed(&mut state, job(3, "FUTURE", false)).is_empty());
    let mut stale = job(4, "SUCCESS", false);
    stale.error = Some(PollError::Read(ReadError::Transport));
    assert!(feed(&mut state, stale).is_empty());
    let mut cancelled = one(job(4, "SUCCESS", false));
    cancelled.cancelled = true;
    assert!(
        state
            .observe(&cancelled, &NotificationSettings::default())
            .is_empty()
    );
    assert_eq!(state.tray().result, BuildResult::Indeterminate);
    assert_eq!(feed(&mut state, job(4, "SUCCESS", false)), [Kind::Fixed]);
    let mut fallback = job(5, "FAILURE", true);
    fallback
        .snapshot
        .as_mut()
        .unwrap()
        .last_build
        .as_mut()
        .unwrap()
        .building = None;
    assert_eq!(feed(&mut state, fallback), [Kind::Started]);
}

#[test]
fn disabled_and_per_kind_muted_notifications_advance_history_without_replay() {
    let mut state = NotificationState::default();
    let mut settings = NotificationSettings {
        enabled: false,
        ..Default::default()
    };
    state.observe(&one(job(1, "SUCCESS", false)), &settings);
    assert!(
        state
            .observe(&one(job(2, "FAILURE", false)), &settings)
            .is_empty()
    );
    settings.enabled = true;
    assert!(
        state
            .observe(&one(job(2, "FAILURE", false)), &settings)
            .is_empty()
    );
    settings.muted.insert(Kind::Fixed);
    assert!(
        state
            .observe(&one(job(3, "SUCCESS", false)), &settings)
            .is_empty()
    );
    settings.muted.clear();
    assert!(
        state
            .observe(&one(job(3, "SUCCESS", false)), &settings)
            .is_empty()
    );
    assert_eq!(
        state.observe(&one(job(4, "FAILURE", false)), &settings)[0].kind,
        Kind::Regressed
    );
}

#[test]
fn build_acknowledgement_expires_and_preserves_independent_activity() {
    let mut state = NotificationState::default();
    let key = key("https://ci.example/");
    assert!(!state.acknowledge_build(&key));
    assert!(!state.clear_build_acknowledgement(&key));
    for (color, result) in [
        ("red_anime", "FAILURE"),
        ("yellow", "UNSTABLE"),
        ("aborted", "ABORTED"),
    ] {
        let mut view = job(1, result, false);
        view.snapshot.as_mut().unwrap().color = color.into();
        view.snapshot.as_mut().unwrap().queue_item =
            Some(serde_json::from_value(serde_json::json!({"stuck":true})).unwrap());
        feed(&mut state, view.clone());
        assert!(state.acknowledge_build(&key));
        assert!(state.is_acknowledged(&key));
        assert_eq!(
            state.tray(),
            BuildStatus {
                result: BuildResult::Successful,
                building: color.ends_with("_anime"),
                stuck: true
            }
        );
        assert_eq!(
            view.status().result,
            BuildResult::from_jenkins(Some(result))
        );
        assert!(feed(&mut state, view).is_empty());
        assert!(state.clear_build_acknowledgement(&key));
        assert!(!state.is_acknowledged(&key));
    }
    feed(&mut state, job(2, "FAILURE", false));
    assert!(state.acknowledge_build(&key));
    assert_eq!(
        feed(&mut state, job(3, "FAILURE", false)),
        [Kind::StillFailing]
    );
    assert!(!state.is_acknowledged(&key));
    assert_eq!(state.tray().result, BuildResult::Failed);
    assert!(!state.clear_build_acknowledgement(&key));
    assert!(state.acknowledge_build(&key));
    assert_eq!(feed(&mut state, job(4, "FAILURE", true)), [Kind::Started]);
    assert!(!state.acknowledge_build(&key));
    feed(&mut state, job(4, "SUCCESS", false));
    assert!(!state.acknowledge_build(&key));
    let mut mismatch = job(5, "FAILURE", false);
    mismatch.snapshot.as_mut().unwrap().color = "yellow".into();
    feed(&mut state, mismatch);
    assert!(!state.acknowledge_build(&key));
}

#[test]
fn project_acknowledgement_survives_builds_but_cannot_hide_stale_state() {
    let mut state = NotificationState::default();
    let key = key("https://ci.example/");
    assert!(!state.set_project_acknowledged(&key, true));
    feed(&mut state, job(1, "FAILURE", false));
    assert!(state.set_project_acknowledged(&key, true));
    assert!(state.is_acknowledged(&key));
    assert!(feed(&mut state, job(2, "FAILURE", true)).is_empty());
    assert_eq!(
        state.tray(),
        BuildStatus {
            result: BuildResult::Successful,
            building: false,
            stuck: false
        }
    );
    assert!(feed(&mut state, job(2, "FAILURE", false)).is_empty());
    let mut cancelled = one(job(2, "FAILURE", false));
    cancelled.cancelled = true;
    assert!(
        state
            .observe(&cancelled, &NotificationSettings::default())
            .is_empty()
    );
    assert!(!state.is_acknowledged(&key));
    assert!(!state.acknowledge_build(&key));
    assert_eq!(state.tray().result, BuildResult::Failed);
    assert!(feed(&mut state, job(2, "FAILURE", false)).is_empty());
    let mut stale = job(2, "FAILURE", false);
    stale.error = Some(PollError::Read(ReadError::Http(503)));
    assert!(feed(&mut state, stale).is_empty());
    assert!(!state.is_acknowledged(&key));
    assert!(!state.acknowledge_build(&key));
    assert_eq!(state.tray().result, BuildResult::Failed);
    assert!(feed(&mut state, job(2, "FAILURE", false)).is_empty());
    assert!(state.is_acknowledged(&key));
    assert!(state.set_project_acknowledged(&key, false));
    assert_eq!(state.tray().result, BuildResult::Failed);
    assert_eq!(
        feed(&mut state, job(3, "FAILURE", false)),
        [Kind::StillFailing]
    );
}

#[test]
fn deselection_prunes_history_and_acknowledgements_by_controller() {
    let mut state = NotificationState::default();
    let first = key("https://one.example/");
    let second = key("https://two.example/");
    let settings = NotificationSettings::default();
    state.observe(
        &report(vec![
            (first.clone(), job(1, "FAILURE", false)),
            (second.clone(), job(1, "FAILURE", false)),
        ]),
        &settings,
    );
    state.acknowledge_build(&first);
    state.set_project_acknowledged(&second, true);
    assert_eq!(state.tray().result, BuildResult::Successful);
    state.observe(
        &report(vec![(second.clone(), job(2, "FAILURE", false))]),
        &settings,
    );
    assert!(!state.is_acknowledged(&first));
    assert!(state.is_acknowledged(&second));
    let events = state.observe(
        &report(vec![
            (first.clone(), job(3, "FAILURE", false)),
            (second.clone(), job(3, "FAILURE", false)),
        ]),
        &settings,
    );
    assert!(events.is_empty());
    assert_eq!(state.tray().result, BuildResult::Failed);
    let empty = report(vec![]);
    state.observe(&empty, &settings);
    assert_eq!(state.tray(), empty.tray);
    assert!(!state.set_project_acknowledged(&second, false));
}

#[test]
fn completion_uses_build_metadata_even_while_job_color_shows_activity() {
    let mut state = NotificationState::default();
    feed(&mut state, job(1, "SUCCESS", false));
    let mut completed = job(2, "FAILURE", false);
    completed.snapshot.as_mut().unwrap().color = "blue_anime".into();
    assert_eq!(feed(&mut state, completed.clone()), [Kind::Regressed]);
    assert_eq!(state.tray().result, BuildResult::Successful);
    assert!(state.tray().building);
    assert!(!state.acknowledge_build(&key("https://ci.example/")));
    completed.snapshot.as_mut().unwrap().color = "red".into();
    assert!(feed(&mut state, completed).is_empty());
    assert!(state.acknowledge_build(&key("https://ci.example/")));
}

#[test]
fn build_acknowledgement_survives_missing_details_and_read_errors_but_not_changed_result() {
    let mut state = NotificationState::default();
    let key = key("https://ci.example/");
    let original = job(1, "FAILURE", false);
    feed(&mut state, original.clone());
    assert!(state.acknowledge_build(&key));
    let mut missing = original.clone();
    missing.snapshot.as_mut().unwrap().last_build = None;
    assert!(feed(&mut state, missing).is_empty());
    assert!(!state.is_acknowledged(&key));
    assert_eq!(state.tray().result, BuildResult::Failed);
    assert!(feed(&mut state, original.clone()).is_empty());
    assert!(state.is_acknowledged(&key));
    let mut stale = original.clone();
    stale.error = Some(PollError::Read(ReadError::Transport));
    assert!(feed(&mut state, stale).is_empty());
    assert!(!state.is_acknowledged(&key));
    assert_eq!(state.tray().result, BuildResult::Failed);
    assert!(feed(&mut state, original).is_empty());
    assert!(state.is_acknowledged(&key));
    assert!(feed(&mut state, job(1, "UNSTABLE", false)).is_empty());
    assert!(!state.is_acknowledged(&key));
    assert!(!state.clear_build_acknowledgement(&key));
    assert_eq!(state.tray().result, BuildResult::Unstable);
}

struct Source(JobSnapshot);
impl SnapshotSource for Source {
    fn begin_refresh(&mut self) {}
    fn snapshot(&mut self, _: &str, _: &str) -> Result<JobSnapshot, PollError> {
        Ok(self.0.clone())
    }
}
#[test]
fn polling_reports_feed_the_same_policy_without_changing_raw_snapshots() {
    let mut config = Configuration::default();
    let base = config.add_server("https://ci.example/", "CI").unwrap();
    config
        .set_selected(
            &base,
            &[DiscoveredJob {
                path: vec!["A".into()],
                job: JobEntry {
                    name: "A".into(),
                    url: format!("{base}job/a/"),
                    class: None,
                    color: Some("blue".into()),
                },
            }],
            true,
        )
        .unwrap();
    let mut poller = Poller::default();
    let control = PollControl::default();
    let settings = NotificationSettings::default();
    let mut state = NotificationState::default();
    for number in 1..=2 {
        let mut source = Source(job(number, "FAILURE", false).snapshot.unwrap());
        let report = poller.refresh(&config, &mut source, &control, &|| {
            Duration::from_secs(number)
        });
        let notifications = state.observe(&report, &settings);
        assert_eq!(notifications.len(), usize::from(number == 2));
        assert!(state.acknowledge_build(&key(&base)));
        assert_eq!(state.tray().result, BuildResult::Successful);
        assert_eq!(report.tray.result, BuildResult::Failed);
    }
}

#[test]
fn restored_project_policy_preserves_history_build_acknowledgement_and_stale_visibility() {
    let mut state = NotificationState::default();
    let k = key("https://ci.example/");
    state.restore_project_acknowledgements([k.clone()].into());
    assert!(feed(&mut state, job(1, "FAILURE", false)).is_empty());
    assert_eq!(state.tray().result, BuildResult::Successful);
    assert!(feed(&mut state, job(2, "FAILURE", false)).is_empty());
    let mut stale = job(2, "FAILURE", false);
    stale.error = Some(PollError::Read(ReadError::Transport));
    state.observe(&one(stale), &NotificationSettings::default());
    assert_ne!(state.tray().result, BuildResult::Successful);
    let mut cancelled = one(job(2, "FAILURE", false));
    cancelled.cancelled = true;
    state.observe(&cancelled, &NotificationSettings::default());
    assert!(!state.is_acknowledged(&k));
    feed(&mut state, job(2, "FAILURE", false));
    assert!(state.acknowledge_build(&k));
    state.restore_project_acknowledgements(Default::default());
    assert!(state.is_acknowledged(&k));
    assert_eq!(
        feed(&mut state, job(3, "FAILURE", false)),
        [Kind::StillFailing]
    );
}
