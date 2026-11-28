use super::*;

#[test]
fn expanded_details_show_and_copy_the_same_encoded_address_in_both_layouts() {
    const CONTROLLER: &str = "https://ci.example/jenkins/";
    let relative = format!("job/Platform/job/feature%252F{}/", "branch".repeat(38));
    let address = format!("{CONTROLLER}{relative}");
    let mut configuration = Configuration::default();
    configuration
        .add_server(CONTROLLER, "Production CI")
        .unwrap();
    let path = vec!["Platform".into(), "feature/api".into()];
    configuration
        .set_selected(
            CONTROLLER,
            &[DiscoveredJob {
                path: path.clone(),
                job: JobEntry {
                    name: "feature/api".into(),
                    url: address.clone(),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    let (mut desktop, monitor, _) = setup(configuration.clone());
    let mut accepted = update(0);
    let (_, mut view) = accepted.report.jobs.pop_first().unwrap();
    view.path = path;
    view.snapshot = None;
    view.error = Some(rusty_jenkins_tray::polling::PollError::Read(
        rusty_jenkins_tray::jenkins::ReadError::Transport,
    ));
    accepted.report.jobs.insert(
        JobKey {
            controller: CONTROLLER.into(),
            relative_url: relative,
        },
        view,
    );
    monitor.borrow_mut().updates.push(accepted);
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder().with_size([640.0, 640.0]).build_ui_state(
        |ui, state: &mut (Desktop, Vec<egui::OutputCommand>)| {
            state.0.show(ui);
            ui.ctx().output_mut(|output| {
                state.1.extend(output.commands.iter().cloned());
            });
        },
        (desktop, Vec::new()),
    );
    for compact in [false, true] {
        if compact {
            h.get_by_label("Compact view").click_accesskit();
            h.run();
            h.get_by_label("Platform / feature/api").click_accesskit();
            h.run();
        }
        assert!(h.query_by_label(&address).is_none());
        h.get_by_label("Build details").click_accesskit();
        h.run();
        let address_bounds = h.get_by_label(&address).rect();
        assert!(address_bounds.width() < h.ctx.content_rect().width());
        assert!(address_bounds.height() > 30.0);
        h.get_by_label("Open project").click_accesskit();
        h.run();
        h.get_by_label("Copy project address").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(
            std::mem::take(&mut h.state_mut().1),
            [
                egui::OutputCommand::OpenUrl(egui::OpenUrl::new_tab(&address)),
                egui::OutputCommand::CopyText(address.clone())
            ]
        );
        h.get_by_label("Build details").click_accesskit();
        h.run();
    }
    assert_eq!(h.state().0.configuration, configuration);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn details_hide_copy_when_the_job_address_is_invalid() {
    let (mut desktop, monitor, _) = setup(config());
    let mut accepted = update(0);
    let (mut key, view) = accepted.report.jobs.pop_first().unwrap();
    key.relative_url = "../credentials/".into();
    accepted.report.jobs.insert(key, view);
    monitor.borrow_mut().updates.push(accepted);
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Build details").click_accesskit();
    h.run();
    assert!(h.query_by_label("Copy project address").is_none());
    assert!(h.query_by_label_contains("credentials/").is_none());
}

#[test]
fn same_frame_hide_takes_precedence_over_address_copy() {
    const ADDRESS: &str = "https://ci.example/job/api/";
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates.push(update(0));
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder()
        .with_size([640.0, 640.0])
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Build details").click_accesskit();
    h.run();

    let position = h.get_by_label(ADDRESS).rect().center();
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(position));
    for _ in 0..3 {
        for pressed in [true, false] {
            h.input_mut().events.push(egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.step();
        }
    }
    for label in ["Hide to tray", "Copy project address"] {
        let (target_node, target_tree) = h.get_by_label(label).accesskit_node().locate();
        h.input_mut()
            .events
            .push(egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_node,
                    target_tree,
                    data: None,
                },
            ));
    }
    h.input_mut().events.push(egui::Event::Copy);
    h.step();
    assert!(!h.state().visible);
    assert!(
        h.output()
            .platform_output
            .commands
            .iter()
            .all(|command| !matches!(command, egui::OutputCommand::CopyText(_))),
        "{:?}",
        h.output().platform_output.commands
    );
}
