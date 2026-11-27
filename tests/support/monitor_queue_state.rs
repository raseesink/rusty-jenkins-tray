use super::*;

fn observation(item: serde_json::Value) -> WorkerUpdate {
    let mut update = running_update(42);
    update.report.jobs.values_mut().next().unwrap().snapshot = Some(
        serde_json::from_value(serde_json::json!({
            "name": "API",
            "color": "red_anime",
            "queueItem": item,
            "lastBuild": {"number": 42, "building": true}
        }))
        .unwrap(),
    );
    update
}

#[test]
fn queue_presence_and_reason_are_visible_with_a_running_build_in_both_layouts() {
    for compact in [false, true] {
        let (mut desktop, monitor, _) = setup(config());
        let reason = "<agent> busy.\nWaiting for an executor.";
        let base = observation(serde_json::json!({
            "why": reason,
            "inQueueSince": 1_700_000_000_123_u64,
        }));
        monitor.borrow_mut().updates.push(base.clone());
        desktop.tick(&egui::Context::default(), 0);
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
        if compact {
            h.get_by_label("Compact view").click_accesskit();
            h.run();
        }
        assert!(
            h.get_all_by_label("Jenkins: Failed | Building")
                .next()
                .is_some()
        );
        let rendered =
            "Queued · Since 2023-11-14 22:13:20 UTC · <agent> busy. Waiting for an executor.";
        h.get_all_by_label(rendered).next().unwrap().scroll_to_me();
        h.run();
        let cue = h.get_all_by_label(rendered).next().unwrap();
        assert!(h.ctx.content_rect().contains_rect(cue.rect()));

        let mut stale = base.clone();
        stale.report.jobs.values_mut().next().unwrap().error =
            Some(rusty_jenkins_tray::polling::PollError::Read(
                rusty_jenkins_tray::jenkins::ReadError::Transport,
            ));
        let mut cancelled = base.clone();
        cancelled.report.cancelled = true;
        let ctx = h.ctx.clone();
        for report in [stale, cancelled, observation(serde_json::Value::Null)] {
            monitor.borrow_mut().updates.push(report);
            h.state_mut().tick(&ctx, 125);
            h.run();
            assert!(
                h.query_by_label_contains("Waiting for an executor")
                    .is_none()
            );
            assert!(h.query_by_label_contains("Since 2023-11-14").is_none());
        }
        monitor.borrow_mut().updates.push(observation(
            serde_json::json!({"stuck": true, "why": " \n ", "inQueueSince": u64::MAX}),
        ));
        h.state_mut().tick(&ctx, 250);
        h.run();
        assert!(
            h.get_all_by_label("Queued · Possibly stuck")
                .next()
                .is_some()
        );
        monitor.borrow_mut().updates.push(base);
        h.state_mut().tick(&ctx, 375);
        h.run();
        assert!(h.get_all_by_label(rendered).next().is_some());
        monitor.borrow_mut().fail = true;
        h.state_mut().tick(&ctx, 500);
        h.run();
        assert!(
            h.query_by_label_contains("Waiting for an executor")
                .is_none()
        );
    }
}

#[test]
fn cancelled_queue_snapshot_does_not_retain_a_stuck_cue_in_the_job_row() {
    let (mut desktop, monitor, _) = setup(config());
    let mut cancelled = observation(serde_json::json!({"id": 42, "stuck": true, "why": "busy"}));
    cancelled.report.cancelled = true;
    monitor.borrow_mut().updates.push(cancelled);
    desktop.tick(&egui::Context::default(), 0);
    let h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    let row_top = h.get_by_label("Platform / API").rect().top();
    assert!(
        !h.query_all_by_label("Jenkins: Failed | Building | Stuck")
            .any(|node| node.rect().top() > row_top)
    );
    assert!(
        h.get_all_by_label("Jenkins: Failed | Building")
            .any(|node| node.rect().top() > row_top)
    );
    assert!(h.query_by_label_contains("Queued ·").is_none());
}

#[test]
fn queue_reason_is_bounded_as_literal_unicode_text() {
    let (mut desktop, monitor, _) = setup(config());
    let why = format!("literal\u{0000}{}", "🛠".repeat(400));
    monitor
        .borrow_mut()
        .updates
        .push(observation(serde_json::json!({"stuck": true, "why": why})));
    desktop.tick(&egui::Context::default(), 0);
    let h = Harness::builder()
        .allow_missing_glyphs()
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    let expected = format!("Queued · Possibly stuck · literal {}…", "🛠".repeat(247));
    assert!(h.get_all_by_label(&expected).next().is_some());
}
