use super::*;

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
        h.get_by_label("Compact view").focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();

        let worker = h.get_by_label("Platform / Worker").rect();
        assert!(worker.top() + 80.0 < detailed_y);
        assert!(h.ctx.content_rect().contains_rect(worker));
        for label in [
            "Production CI",
            "Jenkins: Failed | Building",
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
        h.get_by_label("Compact view").click();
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
    h.get_by_label("Compact view").click_accesskit();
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
