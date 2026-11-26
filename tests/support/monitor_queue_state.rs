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
        let base = observation(serde_json::json!({"why": reason}));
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
        let rendered = "Queued · <agent> busy. Waiting for an executor.";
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
        }
        monitor.borrow_mut().updates.push(observation(
            serde_json::json!({"stuck": true, "why": " \n " }),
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
