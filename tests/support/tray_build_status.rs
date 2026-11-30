use super::*;

#[test]
fn tray_build_status_distinguishes_identically_named_controllers() {
    const ROOT: &str = "https://ci.example/";
    let path = format!("jenkins%20{}/", "context".repeat(26));
    let endpoint = format!("https://ci.example/{path}");
    let mut configuration = config();
    assert_eq!(
        configuration
            .add_server(
                &format!("https://CI.EXAMPLE/{}", path.trim_end_matches('/')),
                "Production CI",
            )
            .unwrap(),
        endpoint
    );
    let mut observation = update(0);
    let mut active = observation.report.jobs.values().next().unwrap().clone();
    active.snapshot.as_mut().unwrap().color = "red_anime".into();
    let idle = observation.report.jobs.values_mut().next().unwrap();
    idle.snapshot.as_mut().unwrap().color = "red".into();
    configuration
        .set_selected(
            &endpoint,
            &[DiscoveredJob {
                path: active.path.clone(),
                job: JobEntry {
                    name: "API".into(),
                    url: format!("{endpoint}job/api/"),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    observation.report.jobs.insert(
        JobKey {
            controller: endpoint.clone(),
            relative_url: "job/api/".into(),
        },
        active,
    );
    let (mut desktop, monitor, _) = setup(configuration.clone());
    let ctx = egui::Context::default();
    monitor.borrow_mut().updates.push(observation);
    desktop.tick(&ctx, 0);
    desktop.action(Action::DisplayBuildStatus, &ctx);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    h.run();

    assert_eq!(h.query_all_by_label("Production CI").count(), 2);
    let rows: Vec<_> = h
        .query_all_by_label("Platform / API")
        .map(|node| node.rect())
        .collect();
    assert_eq!(rows.len(), 2);
    let root = h.get_by_label(ROOT).rect();
    let context = h.get_by_label(&endpoint).rect();
    let building = h.get_by_label("Building").rect();
    assert!(rows[0].bottom() <= root.top());
    assert!(root.bottom() <= rows[1].top());
    assert!(rows[1].y_range().intersects(building.y_range()));
    assert!(building.bottom() <= context.top());
    assert!(context.right() < h.ctx.content_rect().right());
    assert!(context.height() > root.height() * 2.0);
    assert!(rows[1].top() - root.bottom() > root.top() - rows[0].bottom());
    assert_eq!(h.state().configuration, configuration);
    assert_eq!(monitor.borrow().refreshes, 0);
}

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
            {"fullName": " "}, {"fullName": "Grace"}, {"fullName": "Pa\u{202e}t"}
            ]}
        }))
        .unwrap(),
    );
    observation.report.jobs.insert(key.clone(), failed.clone());
    let mut healthy = failed.clone();
    healthy.path = vec!["We\u{2028}b".into()];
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
    desktop.search = "API".into();
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    h.get_by_label("Problems only").click();
    h.run();
    h.state_mut().action(Action::Hide, &ctx);
    tray.borrow_mut().actions.push(Action::DisplayBuildStatus);
    h.state_mut().tick(&ctx, 0);
    h.run();
    assert!(h.state().visible);
    let top = |label| h.get_by_label(label).rect().top();
    for pair in ["Failed", "Platform / API", "Worker", "Successful", "We b"].windows(2) {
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
    assert!(h.query_by_label("Jenkins culprit · Pa t").is_some());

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
    h.state_mut().search.clear();
    h.run();
    assert!(h.query_by_label("Worker").is_some());
    assert!(h.query_by_label("We\u{2028}b").is_none());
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

#[test]
fn tray_build_status_keeps_an_observation_but_omits_an_unconfigured_address() {
    let (mut desktop, monitor, _) = setup(Configuration::default());
    let ctx = egui::Context::default();
    monitor.borrow_mut().updates.push(update(0));
    desktop.tick(&ctx, 0);
    desktop.action(Action::DisplayBuildStatus, &ctx);
    let h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);

    assert!(h.query_by_label("Platform / API").is_some());
    assert!(h.query_by_label("Unknown controller").is_some());
    assert!(h.query_by_label("https://ci.example/").is_none());
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn interrupted_monitoring_suppresses_obsolete_activity_in_status_view() {
    let (desktop, monitor, _) = setup(config());
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    let ctx = egui::Context::default();
    let mut observation = update(0);
    observation
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .color = "blue_anime".into();
    let mut cancelled = observation.clone();
    cancelled.report.cancelled = true;

    monitor.borrow_mut().updates.push(observation.clone());
    h.state_mut().tick(&ctx, 0);
    h.state_mut().action(Action::DisplayBuildStatus, &ctx);
    h.run();
    assert!(h.query_by_label("Successful").is_some());
    assert!(h.query_by_label("Building").is_some());
    assert!(h.query_by_label("Stale").is_none());

    monitor.borrow_mut().updates.push(cancelled);
    h.state_mut().tick(&ctx, 0);
    h.run();
    assert!(h.query_by_label("Indeterminate").is_some());
    assert!(h.query_by_label("Stale").is_some());
    assert!(h.query_by_label("Building").is_none());

    monitor.borrow_mut().updates.push(observation);
    h.state_mut().tick(&ctx, 0);
    h.run();
    assert!(h.query_by_label("Successful").is_some());
    assert!(h.query_by_label("Building").is_some());
    monitor.borrow_mut().fail = true;
    h.state_mut().tick(&ctx, 0);
    h.run();
    assert!(h.query_by_label("Indeterminate").is_some());
    assert!(h.query_by_label("Stale").is_some());
    assert!(h.query_by_label("Building").is_none());
    assert_eq!(monitor.borrow().refreshes, 0);
}
