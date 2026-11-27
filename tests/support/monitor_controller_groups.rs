use super::*;

#[test]
fn controller_disclosure_preserves_identity_across_keyboard_search_and_layout() {
    let primary = "https://ci.example/";
    let secondary = "https://ci2.example/";
    let mut configuration = config();
    configuration
        .add_server(secondary, "Production CI")
        .unwrap();
    configuration
        .set_selected(
            secondary,
            &[DiscoveredJob {
                path: vec!["Delivery".into(), "Docs".into()],
                job: JobEntry {
                    name: "Docs".into(),
                    url: format!("{secondary}job/docs/"),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    let (mut desktop, monitor, _) = setup(configuration.clone());
    let mut observation = update(0);
    let mut docs = observation.report.jobs.values().next().unwrap().clone();
    docs.path = vec!["Delivery".into(), "Docs".into()];
    observation.report.jobs.insert(
        JobKey {
            controller: secondary.into(),
            relative_url: "job/docs/".into(),
        },
        docs,
    );
    monitor.borrow_mut().updates.push(observation.clone());
    desktop.tick(&egui::Context::default(), 0);
    let status = desktop.status();
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);

    for endpoint in [primary, secondary] {
        let group = h
            .get_all_by_label("Production CI")
            .find(|node| node.accesskit_node().data().description() == Some(endpoint))
            .expect("each controller has its own named disclosure");
        assert_eq!(
            group.accesskit_node().role(),
            egui::Role::DisclosureTriangle
        );
        assert_eq!(group.accesskit_node().data().is_expanded(), Some(true));
    }
    h.get_all_by_label("Production CI")
        .find(|node| node.accesskit_node().data().description() == Some(primary))
        .unwrap()
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label("Platform / API").is_none());
    assert!(h.query_by_label("Delivery / Docs").is_some());
    assert!(h.query_by_label(primary).is_some());

    h.state_mut().search = "api".into();
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
    assert!(h.query_by_label("Delivery / Docs").is_none());
    h.state_mut().search.clear();
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    assert!(h.query_by_label("Platform / API").is_none());
    h.get_all_by_label("Production CI")
        .find(|node| node.accesskit_node().data().description() == Some(secondary))
        .unwrap()
        .click_accesskit();
    h.run();
    assert!(h.query_by_label("Delivery / Docs").is_none());
    assert!(h.query_by_label("No monitored jobs yet.").is_none());
    let group = h
        .get_all_by_label("Production CI")
        .find(|node| node.accesskit_node().data().description() == Some(primary))
        .unwrap();
    assert_eq!(group.accesskit_node().data().is_expanded(), Some(false));
    group.click_accesskit();
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
    assert!(h.query_by_label("Delivery / Docs").is_none());
    assert_eq!(h.state().configuration, configuration);
    assert_eq!(h.state().report.as_ref(), Some(&observation.report));
    assert_eq!(h.state().status(), status);
    assert_eq!(monitor.borrow().refreshes, 0);
}
