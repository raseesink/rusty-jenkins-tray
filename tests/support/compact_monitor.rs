use super::*;
use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};

#[test]
fn monitor_badge_keeps_raw_failure_and_activity_after_acknowledgement() {
    for (dark, compact) in [(false, false), (false, true), (true, false), (true, true)] {
        let (mut desktop, monitor, _) = setup(config());
        desktop.dark = dark;
        monitor.borrow_mut().updates.push(running_update(42));
        desktop.tick(&egui::Context::default(), 0);
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
        if compact {
            h.get_by_label("Compact").click_accesskit();
            h.run();
        }
        let badge = h.get_by_label("Failed | Building");
        assert!(h.ctx.content_rect().contains_rect(badge.rect()));
        assert!(
            badge.accesskit_node().children().next().is_some(),
            "the badge must expose navigable text runs"
        );
        assert_eq!(h.state().status().result, BuildResult::Failed);
        assert!(h.state().status().building);

        if compact {
            h.get_by_label("Platform / API").click_accesskit();
            h.run();
        }
        h.get_by_label("Acknowledge project").scroll_to_me();
        h.run();
        h.get_by_label("Acknowledge project").click_accesskit();
        h.run();
        assert_eq!(h.state().status().result, BuildResult::Successful);
        assert!(!h.state().status().building);
        assert!(h.get_all_by_label("Failed | Building").next().is_some());
        assert!(h.get_all_by_label("Last build #42").next().is_some());
        assert_eq!(monitor.borrow().refreshes, 0);
    }
}

#[test]
fn compact_badge_wraps_after_a_long_title_at_minimum_width() {
    let (mut desktop, monitor, _) = setup(config());
    let mut observation = running_update(42);
    let name = "Long job name ".repeat(9);
    observation.report.jobs.values_mut().next().unwrap().path = vec![name.trim().into()];
    monitor.borrow_mut().updates.push(observation);
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    h.get_by_label("Compact").click_accesskit();
    h.run();
    h.get_by_label("Last build #42").scroll_to_me();
    h.run();
    let title = h.get_by_label(name.trim()).rect();
    let badge = h.get_by_label("Failed | Building").rect();
    assert!(title.bottom() < badge.top());
    assert!(
        h.ctx.content_rect().contains_rect(badge),
        "badge {badge:?}, title {title:?}, viewport {:?}",
        h.ctx.content_rect()
    );
    assert!(
        h.ctx
            .content_rect()
            .contains_rect(h.get_by_label("Last build #42").rect())
    );
}

#[test]
fn compact_view_restores_on_restart_and_failed_save_keeps_disclosure() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let (desktop, monitor, _) = removal_desktop(&path);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    assert!(h.query_by_label("Open project").is_some());
    h.get_by_label("Compact").focus();
    h.run();
    h.key_press(egui::Key::Space);
    h.run();
    assert!(h.query_by_label("Open project").is_none());

    let (mut restarted, restarted_monitor, _) =
        setup(ConfigStore::open(&path).unwrap().config().clone());
    restarted.settings = Some(ControllerSettings::open(&path).unwrap());
    restarted_monitor.borrow_mut().updates.push(update(0));
    restarted.tick(&egui::Context::default(), 0);
    let mut reopened = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), restarted);
    assert!(reopened.query_by_label("Platform / API").is_some());
    assert!(reopened.query_by_label("Open project").is_none());

    reopened.get_by_label("Platform / API").click_accesskit();
    reopened.run();
    assert!(reopened.query_by_label("Open project").is_some());
    let checked = reopened.get_by_label("Compact").accesskit_node().toggled();
    let saved = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    reopened.get_by_label("Detailed").click_accesskit();
    reopened.run();
    assert!(reopened.query_by_label("Open project").is_some());
    assert_eq!(
        reopened.get_by_label("Compact").accesskit_node().toggled(),
        checked
    );
    assert!(
        reopened
            .query_by_label_contains("Unable to save view")
            .is_some()
    );
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, saved).unwrap();
    reopened.get_by_label("Detailed").click_accesskit();
    reopened.run();
    assert_ne!(
        reopened.get_by_label("Compact").accesskit_node().toggled(),
        checked
    );
    assert!(
        reopened
            .query_by_label_contains("Unable to save view")
            .is_none()
    );
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(restarted_monitor.borrow().refreshes, 0);
    assert_eq!(ConfigStore::open(&path).unwrap().config(), &config());
}

#[test]
fn attaching_saved_layout_restores_it_without_polling_or_rewriting_an_existing_choice() {
    use rusty_jenkins_tray::config::MonitorLayout;

    let directory = tempfile::tempdir().unwrap();
    let first = directory.path().join("first.json");
    let second = directory.path().join("second.json");
    let (desktop, monitor, _) = removal_desktop(&first);
    let mut store = ConfigStore::open(&second).unwrap();
    store
        .update(|configuration| {
            *configuration = desktop.configuration.clone();
            configuration.set_monitor_layout(MonitorLayout::Compact);
            Ok(())
        })
        .unwrap();
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    let ctx = h.ctx.clone();
    h.state_mut().settings = Some(ControllerSettings::open(&second).unwrap());
    h.state_mut().settings_changed(&ctx);
    h.run();
    assert!(h.query_by_label("Open project").is_none());
    assert!(h.query_by_label("Platform / API").is_some());

    store
        .update(|configuration| {
            configuration.set_monitor_layout(MonitorLayout::Table);
            Ok(())
        })
        .unwrap();
    h.state_mut().settings = Some(ControllerSettings::open(&second).unwrap());
    let saved = std::fs::read(&second).unwrap();
    h.get_by_label("Table").click_accesskit();
    h.run();
    assert!(h.query_by_label("Last build").is_some());
    assert_eq!(std::fs::read(&second).unwrap(), saved);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn saving_layout_during_a_build_preserves_the_accepted_command() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    ConfigStore::open(&path)
        .unwrap()
        .update(|settings| {
            *settings = h.state().configuration.clone();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings = Some(ControllerSettings::open(&path).unwrap());
    h.get_by_label("Run build").click_accesskit();
    h.run();
    let key = started.recv_timeout(Duration::from_secs(2)).unwrap();
    let report = h.state().report.clone();
    let status = h.state().status();
    h.get_by_label("Compact").click_accesskit();
    h.run();
    assert!(ConfigStore::open(&path).unwrap().config().compact_monitor());
    assert!(h.query_by_label("Submitting build…").is_some());
    assert_eq!(h.state().builds.as_ref().unwrap().pending_key(), Some(&key));
    assert_eq!(h.state().report, report);
    assert_eq!(h.state().status(), status);
    assert_eq!(monitor.borrow().refreshes, 0);
    release.send(()).unwrap();
}

#[test]
fn compact_view_shows_current_observations_and_discloses_existing_actions() {
    for dark in [false, true] {
        let (mut desktop, monitor, _) = setup(config());
        desktop.dark = dark;
        let mut observation = running_update(42);
        observation.checked_at = time::UtcDateTime::from_unix_timestamp(110).unwrap();
        let (key, api) = observation
            .report
            .jobs
            .first_entry()
            .unwrap()
            .remove_entry();
        let mut api = api;
        let build = api.snapshot.as_mut().unwrap().last_build.as_mut().unwrap();
        build.timestamp = Some(100_000);
        build.estimated_duration = Some(30_000);
        let mut worker = api.clone();
        worker.path = vec!["Platform".into(), "Worker".into()];
        worker
            .snapshot
            .as_mut()
            .unwrap()
            .last_build
            .as_mut()
            .unwrap()
            .number = 43;
        worker.error = Some(rusty_jenkins_tray::polling::PollError::Read(
            rusty_jenkins_tray::jenkins::ReadError::Transport,
        ));
        observation.report.jobs = BTreeMap::from([
            (key.clone(), api),
            (
                JobKey {
                    relative_url: "job/worker/".into(),
                    ..key
                },
                worker,
            ),
        ]);
        monitor.borrow_mut().updates.push(observation.clone());
        desktop.tick(&egui::Context::default(), 0);
        let status = desktop.status();
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
        assert_eq!(h.get_all_by_label("Open project").count(), 2);
        let detailed_y = h.get_by_label("Platform / Worker").rect().top();
        h.get_by_label("Compact").focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();

        let worker = h.get_by_label("Platform / Worker").rect();
        assert!(worker.top() + 80.0 < detailed_y);
        assert!(
            h.ctx.content_rect().contains_rect(worker),
            "{worker:?} vs {:?}",
            h.ctx.content_rect()
        );
        for label in [
            "Production CI",
            "Failed | Building",
            "Last build #42",
            "Last build #43",
            "Estimated remaining · 20 s",
            "Stale · Read(Transport)",
        ] {
            assert!(h.get_all_by_label(label).next().is_some(), "{label}");
        }
        assert!(h.query_by_label("Open project").is_none());

        h.get_by_label("Platform / Worker").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(h.get_all_by_label("Open project").count(), 1);
        assert_eq!(h.get_all_by_label("Build details").count(), 1);
        h.get_by_label("Platform / API").click();
        h.run();
        assert_eq!(h.get_all_by_label("Open project").count(), 1);

        h.state_mut().search = "wOrKeR".into();
        h.run();
        assert!(h.query_by_label("Platform / API").is_none());
        assert!(h.query_by_label("Platform / Worker").is_some());
        assert!(h.query_by_label("Open project").is_none());
        h.state_mut().search.clear();
        h.get_by_label("Detailed").click();
        h.run();
        assert_eq!(h.get_all_by_label("Open project").count(), 2);
        assert_eq!(h.state().configuration, config());
        assert_eq!(h.state().report.as_ref(), Some(&observation.report));
        assert_eq!(h.state().status(), status);
        assert_eq!(monitor.borrow().refreshes, 0);
    }
}

#[test]
fn collapsed_compact_row_keeps_pending_and_completed_command_feedback() {
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let key = update(0).report.jobs.pop_first().unwrap().0;
    h.get_by_label("Compact").click_accesskit();
    h.run();
    h.get_by_label("Platform / API").click_accesskit();
    h.run();
    h.get_by_label("Run build").click_accesskit();
    h.run();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    h.get_by_label("Platform / API").click_accesskit();
    h.run();
    assert!(h.query_by_label("Run build").is_none());
    assert!(h.query_by_label("Submitting build…").is_some());
    assert_eq!(h.state().builds.as_ref().unwrap().pending_key(), Some(&key));

    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&egui::Context::default(), 125);
        std::thread::yield_now();
    }
    h.run();
    assert!(h.query_by_label("Build queued.").is_some());
    assert_eq!(monitor.borrow().refreshes, 1);
}

#[test]
fn an_open_compact_job_that_leaves_the_report_returns_collapsed() {
    let (mut desktop, monitor, _) = setup(config());
    let initial = update(0);
    monitor.borrow_mut().updates.push(initial.clone());
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Compact").click_accesskit();
    h.run();
    h.get_by_label("Platform / API").click_accesskit();
    h.run();
    assert!(h.query_by_label("Open console").is_some());

    let mut empty = initial.clone();
    empty.report.jobs.clear();
    monitor.borrow_mut().updates = vec![empty, initial];
    h.state_mut().tick(&egui::Context::default(), 0);
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
    assert!(h.query_by_label("Open console").is_none());
}

#[test]
fn compact_selection_clears_when_a_project_is_removed_in_settings() {
    let config_dir = tempfile::tempdir().unwrap();
    let path = config_dir.path().join("settings.json");
    let (desktop, monitor, _) = removal_desktop(&path);
    let key = update(0).report.jobs.pop_first().unwrap().0;
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Compact").click_accesskit();
    h.run();
    let selected = h.state().configuration.clone();
    h.get_by_label("Platform / API").click_accesskit();
    h.run();
    h.get_by_label("Stop monitoring").click_accesskit();
    h.run();
    assert!(h.query_by_label("Platform / API").is_none());
    assert_eq!(monitor.borrow().refreshes, 1);
    assert!(
        !h.state().configuration.servers()[&key.controller]
            .selected
            .contains_key(&key.relative_url)
    );

    rusty_jenkins_tray::config::ConfigStore::open(&path)
        .unwrap()
        .update(|configuration| {
            *configuration = selected;
            Ok(())
        })
        .unwrap();
    h.state_mut().settings =
        Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
    let ctx = h.ctx.clone();
    h.state_mut().settings_changed(&ctx);
    monitor.borrow_mut().updates.push(update(2));
    h.state_mut().tick(&ctx, 125);
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
    assert!(h.query_by_label("Open console").is_none());
}

#[test]
fn compact_title_double_click_opens_the_contextual_destination_once() {
    let mut h = navigation_harness();
    h.get_by_label("Acknowledge project").click_accesskit();
    h.run();
    h.get_by_label("Compact").click_accesskit();
    h.run();
    assert!(h.query_by_label("Open console").is_none());

    for disclosed in [true, false] {
        h.state_mut().1.clear();
        h.run_steps(30);
        h.get_by_label("Platform / API").click();
        h.run();
        assert!(h.state().1.is_empty());
        assert_eq!(h.query_by_label("Open console").is_some(), disclosed);

        h.get_by_label("Platform / API").click();
        h.run();
        assert_eq!(h.state().1, ["https://ci.example/job/api/42/console"]);
        assert_eq!(h.query_by_label("Open console").is_some(), disclosed);
    }
}
