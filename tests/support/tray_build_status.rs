use super::*;

#[test]
fn tray_build_status_groups_all_jobs_and_restores_the_hidden_monitor() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    let mut observation = update(0);
    let (key, failed) = observation.report.jobs.first_key_value().unwrap();
    let key = key.clone();
    let mut failed = failed.clone();
    failed.snapshot = Some(
        serde_json::from_value(serde_json::json!({
            "name": "API",
            "color": "red_anime",
            "lastBuild": {"number": 42, "building": true},
            "queueItem": {"stuck": true},
            "lastFailedBuild": {"number": 40, "culprits": [
                {"fullName": " Ada <CI> "}, null, {"fullName": "Ada <CI>"},
                {"fullName": " "}, {"fullName": "Grace"}
            ]}
        }))
        .unwrap(),
    );
    observation.report.jobs.insert(key.clone(), failed.clone());
    let mut healthy = failed.clone();
    healthy.path = vec!["Web".into()];
    healthy.snapshot = Some(
        serde_json::from_value(serde_json::json!({
            "name":"Web", "color":"blue"
        }))
        .unwrap(),
    );
    observation.report.jobs.insert(
        JobKey {
            relative_url: "job/web/".into(),
            ..key.clone()
        },
        healthy,
    );
    failed.path = vec!["Worker".into()];
    failed.error = Some(rusty_jenkins_tray::polling::PollError::Read(
        rusty_jenkins_tray::jenkins::ReadError::Transport,
    ));
    failed.snapshot.as_mut().unwrap().last_failed_build = None;
    observation.report.jobs.insert(
        JobKey {
            relative_url: "job/worker/".into(),
            ..key.clone()
        },
        failed,
    );
    monitor.borrow_mut().updates.push(observation);
    desktop.tick(&ctx, 0);
    desktop.action(Action::Hide, &ctx);
    tray.borrow_mut().actions.push(Action::DisplayBuildStatus);
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    h.state_mut().search = "API".into();
    h.run();
    h.get_by_label("Problems only").click();
    h.run();
    h.state_mut().tick(&ctx, 0);
    h.run();
    assert!(h.state().visible);
    let top = |label| h.get_by_label(label).rect().top();
    for pair in ["Failed", "Platform / API", "Worker", "Successful", "Web"].windows(2) {
        assert!(top(pair[0]) < top(pair[1]), "{pair:?}");
    }
    assert_eq!(h.query_all_by_label("Production CI").count(), 3);
    assert!(h.query_by_label("Building").is_some());
    assert!(h.query_by_label("Stuck").is_some());
    assert_eq!(h.query_all_by_label("Stale").count(), 1);
    assert!(
        h.query_by_label("Last failure #40 · Jenkins culprits")
            .is_some()
    );
    assert_eq!(
        h.query_all_by_label("Jenkins culprit · Ada <CI>").count(),
        1
    );
    assert!(h.query_by_label("Jenkins culprit · Grace").is_some());

    assert!(h.state_mut().acknowledge_project(&key, true).unwrap());
    h.run();
    assert!(
        h.get_by_label("Successful").rect().top() < h.get_by_label("Platform / API").rect().top()
    );
    assert!(
        h.query_by_label("Last failure #40 · Jenkins culprits")
            .is_none()
    );
    assert!(h.query_by_label("Building").is_none());
    h.get_by_label("Back").click();
    h.run();
    assert_eq!(h.state().search, "API");
    assert!(h.query_by_label("Search jobs").is_some());
    assert!(h.query_by_label("Worker").is_none());
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn empty_tray_build_status_returns_to_about_and_hiding_dismisses_it() {
    let (desktop, monitor, _) = setup(Configuration::default());
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    let ctx = egui::Context::default();
    for action in [Action::About, Action::DisplayBuildStatus] {
        h.state_mut().action(action, &ctx);
        h.run();
    }
    assert!(h.query_by_label("Build status").is_some());
    assert!(h.query_by_label("No build observations yet.").is_some());
    h.get_by_label("Back").click();
    h.run();
    assert!(h.query_by_label("Session diagnostics").is_some());
    for action in [Action::DisplayBuildStatus, Action::Hide, Action::Open] {
        h.state_mut().action(action, &ctx);
    }
    h.run();
    assert!(h.query_by_label("Search jobs").is_some());
    h.state_mut().action(Action::Quit, &ctx);
    h.state_mut().action(Action::DisplayBuildStatus, &ctx);
    h.run();
    assert!(h.query_by_label("Build status").is_none());
    assert_eq!(monitor.borrow().refreshes, 0);
}
