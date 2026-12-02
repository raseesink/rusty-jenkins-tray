use super::*;
use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};

#[test]
fn problems_filter_combines_with_search_and_restores_group_disclosure() {
    const SECONDARY: &str = "https://ci2.example/";
    let mut configuration = config();
    configuration.add_server(SECONDARY, "Delivery CI").unwrap();
    let mut accepted = update(0);
    for (name, color, stale, stuck) in [
        ("Healthy job", "blue", false, false),
        ("Building job", "blue_anime", false, false),
        ("Test failure", "yellow", false, false),
        ("Indeterminate job", "grey", false, false),
        ("Stale job", "blue", true, false),
        ("Stuck job", "blue", false, true),
        ("Disabled job", "disabled", false, false),
        ("Aborted job", "aborted", false, false),
        ("Unknown job", "unexpected", false, false),
    ] {
        let relative_url = format!("job/{}/", name.replace(' ', "-"));
        let path = vec![name.into()];
        configuration
            .set_selected(
                SECONDARY,
                &[DiscoveredJob {
                    path: path.clone(),
                    job: JobEntry {
                        name: name.into(),
                        url: format!("{SECONDARY}{relative_url}"),
                        class: None,
                        color: None,
                    },
                }],
                true,
            )
            .unwrap();
        let snapshot = serde_json::from_value(serde_json::json!({
            "name": name, "color": color, "queueItem": {"id": 9, "stuck": stuck}
        }))
        .unwrap();
        accepted.report.jobs.insert(
            JobKey {
                controller: SECONDARY.into(),
                relative_url,
            },
            JobView {
                path,
                snapshot: Some(snapshot),
                last_success: None,
                error: stale.then_some(rusty_jenkins_tray::polling::PollError::Read(
                    rusty_jenkins_tray::jenkins::ReadError::Transport,
                )),
            },
        );
    }
    let (mut desktop, monitor, _) = setup(configuration.clone());
    monitor.borrow_mut().updates.push(accepted.clone());
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(h.query_by_label("Healthy job").is_some());
    h.get_by_label("Delivery CI").click_accesskit();
    h.run();
    assert!(h.query_by_label("Healthy job").is_none());
    h.get_by_label("Acknowledge project").click_accesskit();
    h.run();
    let status = h.state().status();
    assert_ne!(status.result, BuildResult::Failed);
    h.get_by_label("Production CI").click_accesskit();
    h.run();
    assert!(h.query_by_label("Platform / API").is_none());

    let control = h.get_by_label("Problems only");
    assert!(h.ctx.content_rect().contains_rect(control.rect()));
    control.focus();
    h.run();
    h.key_press(egui::Key::Space);
    h.run();
    for layout in ["Detailed", "Compact", "Table"] {
        if layout == "Table" {
            h.set_size(egui::vec2(640.0, 680.0)).run();
        }
        h.get_by_label(layout).click_accesskit();
        h.run();
        assert!(h.query_by_label("5 matching jobs").is_some());
        for name in [
            "Platform / API",
            "Test failure",
            "Indeterminate job",
            "Stale job",
            "Stuck job",
        ] {
            assert!(h.query_by_label(name).is_some(), "{layout}: {name}");
        }
        for name in [
            "Healthy job",
            "Building job",
            "Disabled job",
            "Aborted job",
            "Unknown job",
        ] {
            assert!(h.query_by_label(name).is_none(), "{name}");
        }
    }

    h.state_mut().search = "sTaLe".into();
    h.run();
    assert!(h.query_by_label("Stale job").is_some());
    assert!(h.query_by_label("1 matching job").is_some());
    assert!(h.query_by_label("Platform / API").is_none());
    h.state_mut().search = "healthy".into();
    h.run();
    assert!(h.query_by_label("No problems match your search.").is_some());
    h.state_mut().search.clear();
    h.get_by_label("Problems only").click_accesskit();
    h.run();
    assert!(h.query_by_label("Platform / API").is_none());
    assert!(h.query_by_label("Stale job").is_none());
    assert!(h.query_by_label("Production CI").is_some());
    assert!(h.query_by_label("Delivery CI").is_some());
    assert!(h.query_by_label("10 matching jobs").is_some());
    assert_eq!(h.state().report.as_ref(), Some(&accepted.report));
    assert_eq!(h.state().configuration, configuration);
    assert_eq!(h.state().status(), status);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn problems_filter_distinguishes_waiting_empty_and_expired_queue_evidence() {
    let (desktop, monitor, _) = setup(config());
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Problems only").click_accesskit();
    h.run();
    assert!(h.query_by_label("Connecting to Jenkins…").is_some());
    assert!(h.query_by_label("No reported problems.").is_none());
    assert!(h.query_by_label("No monitored jobs yet.").is_none());

    let mut queued = update(0);
    queued.report.jobs.values_mut().next().unwrap().snapshot = Some(
        serde_json::from_value(serde_json::json!({
            "name": "API", "color": "blue", "queueItem": {"id": 9, "stuck": true}
        }))
        .unwrap(),
    );
    let ctx = h.ctx.clone();
    monitor.borrow_mut().updates.push(queued.clone());
    h.state_mut().tick(&ctx, 125);
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
    assert!(h.query_by_label("Queued · Possibly stuck").is_some());

    queued.report.cancelled = true;
    monitor.borrow_mut().updates.push(queued);
    h.state_mut().tick(&ctx, 250);
    h.run();
    assert!(h.query_by_label("Platform / API").is_none());
    assert!(h.query_by_label("No reported problems.").is_some());

    let (empty, _, _) = setup(Configuration::default());
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), empty);
    h.get_by_label("Problems only").click_accesskit();
    h.run();
    assert!(h.query_by_label("No monitored jobs yet.").is_some());
    assert!(h.query_by_label("No reported problems.").is_none());
}

#[test]
fn problems_filter_waits_for_observations_after_replacing_all_selected_jobs() {
    let (mut desktop, monitor, _) = setup(config());
    monitor.borrow_mut().updates.push(update(0));
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    h.get_by_label("Problems only").click_accesskit();
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());

    const REPLACEMENT: &str = "https://replacement.example/";
    let mut configuration = Configuration::default();
    configuration
        .add_server(REPLACEMENT, "Replacement CI")
        .unwrap();
    configuration
        .set_selected(
            REPLACEMENT,
            &[DiscoveredJob {
                path: vec!["Worker".into()],
                job: JobEntry {
                    name: "Worker".into(),
                    url: format!("{REPLACEMENT}job/worker/"),
                    class: None,
                    color: None,
                },
            }],
            true,
        )
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    ConfigStore::open(&path)
        .unwrap()
        .update(|saved| {
            *saved = configuration;
            Ok(())
        })
        .unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().settings = Some(ControllerSettings::open(&path).unwrap());
    h.state_mut().settings_changed(&ctx);
    h.run();
    assert!(h.state().report.as_ref().unwrap().jobs.is_empty());
    assert!(h.query_by_label("Platform / API").is_none());
    assert!(h.query_by_label("Connecting to Jenkins…").is_some());
    assert!(h.query_by_label("No monitored jobs yet.").is_none());
    assert!(h.query_by_label("No reported problems.").is_none());
    assert_eq!(monitor.borrow().refreshes, 1);
}
