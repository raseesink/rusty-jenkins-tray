use super::*;

fn sorted_monitor() -> (Harness<'static, Desktop>, Rc<RefCell<MonitorState>>) {
    let mut configuration = config();
    let second = configuration
        .add_server("https://second.example/", "Secondary CI")
        .unwrap();
    let mut observation = update(0);
    let (_, original) = observation.report.jobs.pop_first().unwrap();
    for (controller, label, latest, success, failure) in [
        (
            "https://ci.example/",
            "API",
            Some(100),
            Some(100),
            Some(200),
        ),
        (
            "https://ci.example/",
            "Docs",
            Some(200),
            Some(300),
            Some(300),
        ),
        (
            "https://ci.example/",
            "Web",
            Some(300),
            Some(200),
            Some(200),
        ),
        ("https://ci.example/", "Worker", Some(u64::MAX), None, None),
        (&second, "Release", Some(900), Some(900), Some(900)),
    ] {
        let mut row = original.clone();
        row.path = vec!["Platform".into(), label.into()];
        row.snapshot = Some(
            serde_json::from_value(serde_json::json!({
                "name": label,
                "color": "red",
                "lastBuild": {"number": 42, "timestamp": latest},
                "lastSuccessfulBuild": {"number": 21, "timestamp": success},
                "lastFailedBuild": {"number": 41, "timestamp": failure}
            }))
            .unwrap(),
        );
        if label == "Docs" {
            row.error = Some(rusty_jenkins_tray::polling::PollError::Read(
                rusty_jenkins_tray::jenkins::ReadError::Transport,
            ));
        }
        observation.report.jobs.insert(
            JobKey {
                controller: controller.into(),
                relative_url: format!("job/{}/", label.to_lowercase()),
            },
            row,
        );
    }
    let (mut desktop, monitor, _) = setup(configuration);
    monitor.borrow_mut().updates.push(observation);
    desktop.tick(&egui::Context::default(), 0);
    let h = Harness::builder()
        .with_size([900., 1300.])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    (h, monitor)
}

fn assert_rows(h: &Harness<'_, Desktop>, labels: &[&str]) {
    let tops: Vec<_> = labels
        .iter()
        .map(|label| h.get_all_by_label(*label).next().unwrap().rect().top())
        .collect();
    assert!(
        tops.windows(2).all(|pair| pair[0] < pair[1]),
        "{labels:?}: {tops:?}"
    );
}

fn choose(h: &mut Harness<'_, Desktop>, current: &str, next: &str) {
    let selector = h.get_by_role(egui::accesskit::Role::ComboBox);
    assert_eq!(selector.accesskit_node().value().as_deref(), Some(current));
    selector.click();
    h.run();
    h.get_by_label(next).click();
    h.run();
}

#[test]
fn date_choices_sort_each_group_and_keep_default_ties_and_missing_dates() {
    let (mut h, monitor) = sorted_monitor();
    let configuration = h.state().configuration.clone();
    let report = h.state().report.clone();
    let status = h.state().status();
    assert!(h.query_by_label("Sort jobs").is_some());
    let base = [
        "Platform / API",
        "Platform / Docs",
        "Platform / Web",
        "Platform / Worker",
    ];
    assert_rows(&h, &base);
    choose(&mut h, "Default order", "Latest build");
    assert_rows(&h, &[base[2], base[1], base[0], base[3]]);
    h.get_by_label("Compact view").click();
    h.run();
    choose(&mut h, "Latest build", "Latest success");
    assert_rows(
        &h,
        &[
            base[1],
            base[2],
            base[0],
            base[3],
            "https://second.example/",
            "Platform / Release",
        ],
    );
    choose(&mut h, "Latest success", "Latest failure");
    assert_rows(&h, &[base[1], base[0], base[2], base[3]]);
    assert!(
        h.get_all_by_label("Stale · Read(Transport)")
            .next()
            .is_some()
    );
    h.state_mut().search = "wEb".into();
    h.run();
    assert!(h.query_by_label(base[2]).is_some());
    assert!(h.query_by_label(base[1]).is_none());
    choose(&mut h, "Latest failure", "Default order");
    assert_eq!(h.state().search, "wEb");
    h.state_mut().search.clear();
    h.run();
    assert_rows(&h, &base);
    assert_eq!(h.state().report, report);
    assert_eq!(h.state().configuration, configuration);
    assert_eq!(h.state().status(), status);
    assert_eq!(monitor.borrow().refreshes, 0);
}
