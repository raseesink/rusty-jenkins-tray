use super::*;

#[test]
fn expanded_details_show_and_copy_the_same_encoded_address_in_both_layouts() {
    const CONTROLLER: &str = "https://ci.example/jenkins/";
    const RELATIVE: &str = "job/Platform/job/feature%252Fapi/";
    const ADDRESS: &str = "https://ci.example/jenkins/job/Platform/job/feature%252Fapi/";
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
                    url: ADDRESS.into(),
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
            relative_url: RELATIVE.into(),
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
        assert!(h.query_by_label(ADDRESS).is_none());
        h.get_by_label("Build details").click_accesskit();
        h.run();
        assert!(h.query_by_label(ADDRESS).is_some());
        h.get_by_label("Open project").click_accesskit();
        h.run();
        h.get_by_label("Copy project address").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(
            std::mem::take(&mut h.state_mut().1),
            [
                egui::OutputCommand::OpenUrl(egui::OpenUrl::new_tab(ADDRESS)),
                egui::OutputCommand::CopyText(ADDRESS.into())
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
