use super::*;

fn right_click<State>(h: &mut Harness<'_, State>, pos: egui::Pos2) {
    h.input_mut().events.push(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
}

#[test]
fn compact_job_context_menu_opens_a_validated_link_without_disclosure() {
    let mut h = navigation_harness();
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    let title = h.get_by_label("Platform / API").rect().center();
    assert!(h.query_by_label("Open console").is_none());
    right_click(&mut h, title);
    assert!(h.query_by_label("Open console").is_some());
    assert!(h.query_by_label("Build details").is_none());
    h.get_by_label("Open console").click_accesskit();
    h.run();
    assert_eq!(h.state().1, ["https://ci.example/job/api/42/console"]);
    assert!(h.query_by_label("Open console").is_none());
}

#[test]
fn keyboard_job_context_menu_confirms_the_observed_build() {
    let (mut h, monitor, started, _release) = build_harness(Ok(()));
    monitor.borrow_mut().updates.push(running_update(63));
    let ctx = h.ctx.clone();
    h.state_mut().tick(&ctx, 0);
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    h.get_all_by_label("Platform / API").next().unwrap().focus();
    h.run();
    h.key_press(egui::Key::Menu);
    h.run();
    for _ in 0..9 {
        if h.get_by_label("Abort build").is_focused() {
            break;
        }
        h.key_press(egui::Key::ArrowDown);
        h.run();
    }
    assert!(h.get_by_label("Abort build").is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label("Abort build #63?").is_some());
    let key = update(0).report.jobs.pop_first().unwrap().0;
    assert_eq!(
        h.state_mut().request_build(key),
        Err(rusty_jenkins_tray::desktop::builds::BuildError::Busy)
    );
    assert!(started.try_recv().is_err());
}

#[test]
fn detailed_job_context_menu_is_additional_and_escape_dismisses_it() {
    let mut h = navigation_harness();
    let title = h.get_by_label("Platform / API").rect().center();
    assert_eq!(h.get_all_by_label("Open project").count(), 1);
    right_click(&mut h, title);
    assert_eq!(h.get_all_by_label("Open project").count(), 2);
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.get_all_by_label("Open project").count(), 1);
    assert!(h.state().1.is_empty());
}

fn open_from_shortcut<State>(h: &mut Harness<'_, State>) {
    h.get_all_by_label("Platform / API").next().unwrap().focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::F10,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::SHIFT,
        });
        h.step();
    }
    h.run();
}

#[test]
fn switching_monitor_layout_dismisses_the_old_job_context_menu() {
    let mut h = navigation_harness();
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    open_from_shortcut(&mut h);
    assert_eq!(h.get_all_by_label("Open project").count(), 1);
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    assert_eq!(h.get_all_by_label("Open project").count(), 1);
}

#[test]
fn job_context_menu_escape_restores_keyboard_focus_and_filtering_closes_the_owner() {
    let mut h = navigation_harness();
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    open_from_shortcut(&mut h);
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert!(h.get_by_label("Open project").is_focused());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Open project").is_none());
    assert!(h.get_by_label("Platform / API").is_focused());
    open_from_shortcut(&mut h);
    assert!(h.query_by_label("Open project").is_some());
    h.state_mut().0.search = "absent job".into();
    h.run();
    assert!(h.query_by_label("Open project").is_none());
    h.state_mut().0.search.clear();
    h.run();
    assert!(h.query_by_label("Open project").is_none());
    assert!(h.state().1.is_empty());
}

#[test]
fn job_context_menu_does_not_dispatch_in_a_navigation_or_hide_frame() {
    for terminal in [Action::About, Action::Hide, Action::Quit] {
        let next_action = Rc::new(std::cell::Cell::new(None));
        let callback = next_action.clone();
        let mut h = navigation_harness_with(move |desktop, ctx| {
            if let Some(action) = callback.take() {
                desktop.action(action, ctx);
            }
        });
        h.get_by_label("Compact view").click_accesskit();
        h.run();
        open_from_shortcut(&mut h);
        h.get_by_label("Open console").click_accesskit();
        next_action.set(Some(terminal));
        h.run();
        assert!(h.state().1.is_empty(), "{terminal:?}");
        assert!(h.query_by_label("Open console").is_none(), "{terminal:?}");
    }
}

#[test]
fn a_run_request_is_discarded_when_an_earlier_job_opens_a_confirmation_in_the_same_frame() {
    let (mut h, monitor, started, _release) = build_harness(Ok(()));
    let mut running = running_update(63);
    let (key, view) = running.report.jobs.first_key_value().unwrap();
    let controller = key.controller.clone();
    let mut other_key = key.clone();
    other_key.relative_url = "job/worker/".into();
    let mut other_view = view.clone();
    other_view.path = vec!["Worker".into()];
    let worker = DiscoveredJob {
        path: other_view.path.clone(),
        job: JobEntry {
            name: "Worker".into(),
            url: format!("{controller}{}", other_key.relative_url),
            color: None,
            class: None,
        },
    };
    running.report.jobs.insert(other_key, other_view);
    h.state_mut()
        .configuration
        .set_selected(&controller, &[worker], true)
        .unwrap();
    monitor.borrow_mut().updates.push(running);
    let ctx = h.ctx.clone();
    h.state_mut().tick(&ctx, 0);
    h.run();
    h.get_all_by_label("Abort build")
        .next()
        .unwrap()
        .click_accesskit();
    h.get_all_by_label("Run build")
        .last()
        .unwrap()
        .click_accesskit();
    h.run();
    assert!(h.query_by_label("Abort build #63?").is_some());
    assert!(h.state().builds.as_ref().unwrap().pending_key().is_none());
    assert!(started.try_recv().is_err());
}
