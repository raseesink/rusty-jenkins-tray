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
        .map(|&label| h.get_all_by_label(label).next().unwrap().rect().top())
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

#[test]
fn compact_sort_shows_the_selected_build_date_and_keeps_keyboard_disclosure() {
    let (mut h, _) = sorted_monitor();
    h.get_by_label("Compact view").click();
    h.run();
    h.get_by_label("Platform / API").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();

    h.get_by_role(egui::accesskit::Role::ComboBox).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    for _ in 0..3 {
        h.key_press(egui::Key::ArrowDown);
        h.run();
        if h.get_by_label("Latest success").is_focused() {
            break;
        }
    }
    assert!(h.get_by_label("Latest success").is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    assert_rows(&h, &["Platform / Docs", "Platform / Web", "Platform / API"]);
    assert_eq!(h.get_all_by_label("Open project").count(), 1);
    let target = h.get_by_label("Open project").rect();
    assert!(target.top() > h.get_by_label("Platform / API").rect().bottom());
    assert!(target.bottom() < h.get_by_label("Platform / Worker").rect().top());
    assert!(
        h.get_all_by_label("Last success · 1970-01-01 00:00:00 UTC")
            .next()
            .is_some()
    );
    assert!(
        h.get_all_by_label("Last success · Not available")
            .next()
            .is_some()
    );
}

#[test]
fn sort_uses_the_search_row_on_the_standard_window_and_wraps_at_minimum_size() {
    let (mut h, _) = sorted_monitor();
    for dark in [false, true] {
        h.state_mut().dark = dark;
        h.set_size(egui::vec2(960.0, 680.0)).run();
        let search = h.get_by_label("Search jobs").rect();
        let sort = h.get_by_role(egui::accesskit::Role::ComboBox).rect();
        assert!(
            sort.y_range().intersects(search.y_range()),
            "sort {sort:?} vs search {search:?}"
        );
        h.set_size(egui::vec2(640.0, 420.0)).run();
        let sort = h.get_by_role(egui::accesskit::Role::ComboBox).rect();
        assert!(h.ctx.content_rect().contains_rect(sort));
    }
}
