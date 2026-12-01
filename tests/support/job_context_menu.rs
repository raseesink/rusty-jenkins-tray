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

const PARAMETER_ACTION: &str = "Build with parameters…";

fn parameterized_job(h: &mut NavigationHarness) {
    let desktop = &mut h.state_mut().0;
    let mut report = update(0).report;
    let mut view = report.jobs.pop_first().unwrap().1;
    view.snapshot = Some(
        serde_json::from_value(serde_json::json!({
            "name": "API",
            "color": "blue",
            "buildable": true,
            "property": [{"_class": "hudson.model.ParametersDefinitionProperty"}],
            "url": "https://unrelated.example/"
        }))
        .unwrap(),
    );
    let key = JobKey {
        controller: "https://ci.example/context/".into(),
        relative_url: "job/Team/job/release%252Fcandidate/".into(),
    };
    desktop
        .configuration
        .add_server(&key.controller, "Fixture")
        .unwrap();
    desktop
        .configuration
        .set_selected(
            &key.controller,
            &[DiscoveredJob {
                path: view.path.clone(),
                job: JobEntry {
                    name: "API".into(),
                    url: format!("{}{}", key.controller, key.relative_url),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    report.jobs.insert(key, view);
    desktop.report = Some(report);
}

#[test]
fn parameterized_build_opens_the_validated_form_from_both_layouts_and_keyboard_menu() {
    let (mut h, started, release) = parameterized_harness(false);
    h.run();
    assert!(h.query_by_label(PARAMETER_ACTION).is_some());
    assert!(h.query_by_label("Run build").is_none());
    h.get_by_label(PARAMETER_ACTION).click_accesskit();
    h.run();
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    open_from_shortcut(&mut h);
    for _ in 0..10 {
        if h.get_by_label(PARAMETER_ACTION).is_focused() {
            break;
        }
        h.key_press(egui::Key::ArrowDown);
        h.run();
    }
    assert!(h.get_by_label(PARAMETER_ACTION).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("Platform / API").click_accesskit();
    h.run();
    h.get_by_label(PARAMETER_ACTION).click_accesskit();
    h.run();
    assert_eq!(
        h.state().1,
        ["https://ci.example/context/job/Team/job/release%252Fcandidate/build"; 3]
    );
    assert!(started.try_recv().is_err());
    let builds = h.state().0.builds.as_ref().unwrap();
    assert!(builds.pending_key().is_none());
    assert!(builds.last.is_none());
    drop(release);
}

fn parameterized_harness(
    worker_failed: bool,
) -> (
    NavigationHarness,
    std::sync::mpsc::Receiver<JobKey>,
    std::sync::mpsc::Sender<()>,
) {
    let (entered, started) = std::sync::mpsc::channel();
    let (release, wait) = std::sync::mpsc::channel();
    let (desktop, monitor, _) = setup(config());
    let mut h = navigation_harness_for_desktop(desktop, |_, _| {});
    h.state_mut().0.builds = Some(rusty_jenkins_tray::desktop::builds::BuildActions::new(
        std::sync::Arc::new(GatedBuild {
            entered,
            release: std::sync::Mutex::new(wait),
            result: Ok(()),
        }),
    ));
    parameterized_job(&mut h);
    if worker_failed {
        monitor.borrow_mut().fail = true;
        h.state_mut().0.tick(&egui::Context::default(), 0);
    }
    (h, started, release)
}

#[test]
fn stale_cancelled_failed_and_unbuildable_parameter_observations_cannot_submit() {
    for block in ["stale", "cancelled", "worker failed", "unbuildable"] {
        let (mut h, started, _release) = parameterized_harness(block == "worker failed");
        let desktop = &mut h.state_mut().0;
        let report = desktop.report.as_mut().unwrap();
        let key = report.jobs.first_key_value().unwrap().0.clone();
        let view = report.jobs.get_mut(&key).unwrap();
        match block {
            "stale" => {
                view.error = Some(rusty_jenkins_tray::polling::PollError::Read(
                    rusty_jenkins_tray::jenkins::ReadError::Transport,
                ))
            }
            "cancelled" => report.cancelled = true,
            "worker failed" => {}
            "unbuildable" => view.snapshot.as_mut().unwrap().buildable = Some(false),
            _ => unreachable!(),
        }
        h.run();
        assert!(
            h.get_by_label(PARAMETER_ACTION)
                .accesskit_node()
                .is_disabled(),
            "{block}"
        );
        assert!(h.query_by_label("Run build").is_none(), "{block}");
        h.get_by_label(PARAMETER_ACTION).click_accesskit();
        h.run();
        let rejected = h.state_mut().0.request_build(key).unwrap_err();
        assert_eq!(
            rejected.to_string(),
            "Open Jenkins to enter this job's build parameters."
        );
        assert!(h.state().1.is_empty(), "{block}");
        assert!(started.try_recv().is_err(), "{block}");
    }
}

#[test]
fn parameter_form_request_is_discarded_when_a_confirmation_opens_in_the_same_frame() {
    let (mut h, started, _release) = parameterized_harness(false);
    h.set_size(egui::vec2(900.0, 1300.0));
    h.state_mut()
        .0
        .report
        .as_mut()
        .unwrap()
        .jobs
        .extend(running_update(63).report.jobs);
    h.run();
    assert!(
        !h.get_by_label(PARAMETER_ACTION)
            .accesskit_node()
            .is_disabled()
    );
    h.get_all_by_label("Abort build")
        .next()
        .unwrap()
        .click_accesskit();
    h.get_by_label(PARAMETER_ACTION).click_accesskit();
    h.run();
    assert!(h.query_by_label("Abort build #63?").is_some());
    assert!(h.state().1.is_empty());
    assert!(started.try_recv().is_err());
}
