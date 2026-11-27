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

#[test]
fn native_disclosure_requests_set_the_requested_state() {
    use egui::accesskit::{Action, ActionRequest};

    let (mut desktop, monitor, _) = setup(config());
    desktop.dark = true;
    monitor.borrow_mut().updates.push(update(0));
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    let heading = h.get_by_label("Production CI");
    assert!(h.ctx.content_rect().contains_rect(heading.rect()));
    let (target_node, target_tree) = heading.accesskit_node().locate();
    for (action, expanded) in [
        (Action::Collapse, false),
        (Action::Collapse, false),
        (Action::Expand, true),
        (Action::Expand, true),
    ] {
        h.event(egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            target_node,
            target_tree,
            data: None,
        }));
        h.run();
        assert_eq!(
            h.get_by_label("Production CI")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(expanded),
        );
        assert_eq!(h.query_by_label("Platform / API").is_some(), expanded);
    }
}

#[test]
fn readding_a_removed_controller_starts_expanded() {
    use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};

    let path = tempfile::tempdir().unwrap();
    let path = path.path().join("settings.json");
    let (desktop, monitor, _) = removal_desktop(&path);
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    h.get_by_label("Production CI").click_accesskit();
    h.run();
    assert!(h.query_by_label("Platform / API").is_none());
    let ctx = h.ctx.clone();
    let settings = h.state_mut().settings.as_mut().unwrap();
    assert!(settings.select("https://ci.example/"));
    settings.request_remove();
    assert!(settings.confirm_remove().unwrap());
    h.state_mut().settings_changed(&ctx);
    assert!(h.state().configuration.servers().is_empty());

    ConfigStore::open(&path)
        .unwrap()
        .update(|configuration| {
            *configuration = config();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings = Some(ControllerSettings::open(&path).unwrap());
    h.state_mut().settings_changed(&ctx);
    monitor.borrow_mut().updates.push(update(2));
    h.state_mut().tick(&ctx, 125);
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
}

#[test]
fn accepted_build_finishes_while_its_controller_is_collapsed() {
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    h.get_by_label("Run build").click_accesskit();
    h.run();
    let key = started.recv_timeout(Duration::from_secs(2)).unwrap();
    h.get_by_label("Production CI").click_accesskit();
    h.run();
    assert!(h.query_by_label("Run build").is_none());
    assert_eq!(h.state().builds.as_ref().unwrap().pending_key(), Some(&key));
    assert_eq!(monitor.borrow().refreshes, 0);

    release.send(()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let ctx = h.ctx.clone();
    while h.state().builds.as_ref().unwrap().pending_key().is_some() {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().tick(&ctx, 125);
        std::thread::yield_now();
    }
    h.run();
    assert_eq!(monitor.borrow().refreshes, 1);
    h.get_by_label("Production CI").click_accesskit();
    h.run();
    assert!(h.query_by_label("Build queued.").is_some());
    assert!(started.try_recv().is_err());
}
