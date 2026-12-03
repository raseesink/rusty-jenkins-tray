use super::*;
use egui::accesskit::SortDirection;
use rusty_jenkins_tray::config::MonitorLayout;

const PRIMARY: &str = "https://ci.example/";
const SECONDARY: &str = "https://ci2.example/";

fn fixture(
    jobs: &[(&str, &str, &str, Option<u64>)],
) -> (Desktop, Rc<RefCell<MonitorState>>, WorkerUpdate) {
    let mut configuration = config();
    configuration.set_monitor_layout(MonitorLayout::Table);
    configuration
        .add_server(SECONDARY, "Production CI")
        .unwrap();
    let mut update = update(0);
    update.report.jobs.clear();
    for &(controller, relative_url, name, timestamp) in jobs {
        let path = vec![name.to_owned()];
        configuration
            .set_selected(
                controller,
                &[DiscoveredJob {
                    path: path.clone(),
                    job: JobEntry {
                        name: name.to_owned(),
                        url: format!("{controller}{relative_url}"),
                        class: None,
                        color: None,
                    },
                }],
                true,
            )
            .unwrap();
        update.report.jobs.insert(
            JobKey {
                controller: controller.into(),
                relative_url: relative_url.into(),
            },
            JobView {
                path,
                snapshot: Some(
                    serde_json::from_value(serde_json::json!({
                        "name": name, "color": "red_anime", "queueItem": { "id": 8, "stuck": true },
                        "lastBuild": { "number": 123, "building": true, "timestamp": timestamp },
                        "lastSuccessfulBuild": { "number": 122, "timestamp": timestamp }
                    }))
                    .unwrap(),
                ),
                last_success: None,
                error: None,
            },
        );
    }
    let (mut desktop, monitor, _) = setup(configuration);
    monitor.borrow_mut().updates.push(update.clone());
    desktop.tick(&egui::Context::default(), 0);
    (desktop, monitor, update)
}

#[test]
fn table_sorts_both_directions_with_stable_ties_and_missing_dates_at_minimum_width() {
    let (mut desktop, monitor, mut report) = fixture(&[
        (PRIMARY, "job/a/", "Missing", None),
        (PRIMARY, "job/b/", "Tied first", Some(2000)),
        (PRIMARY, "job/c/", "Tied second", Some(2000)),
        (PRIMARY, "job/d/", "Oldest", Some(1000)),
        (PRIMARY, "job/e/", "Invalid date", Some(u64::MAX)),
        (SECONDARY, "job/a/", "Newest", Some(3000)),
    ]);
    report.report.jobs.values_mut().next().unwrap().snapshot = None;
    monitor.borrow_mut().updates.push(report.clone());
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::builder()
        .with_size([960.0, 680.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    assert!(h.query_by_label("6 matching jobs").is_some());
    fn rect(h: &Harness<'_, Desktop>, name: &str) -> egui::Rect {
        h.get_by_label(name).rect()
    }
    let assert_order = |h: &Harness<'_, Desktop>, labels: &[&str]| {
        for pair in labels.windows(2) {
            assert!(rect(h, pair[0]).top() < rect(h, pair[1]).top(), "{pair:?}");
        }
    };
    assert_order(
        &h,
        &[
            "Missing",
            "Tied first",
            "Tied second",
            "Oldest",
            "Invalid date",
            "Newest",
        ],
    );
    h.get_by_label("Last success").click();
    h.run();
    assert_order(
        &h,
        &[
            "Tied first",
            "Tied second",
            "Oldest",
            "Missing",
            "Invalid date",
            "Newest",
        ],
    );
    assert_eq!(
        h.get_by_label("Last success")
            .accesskit_node()
            .data()
            .sort_direction(),
        Some(SortDirection::Descending)
    );
    h.get_by_label("Last success").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_order(
        &h,
        &[
            "Oldest",
            "Tied first",
            "Tied second",
            "Missing",
            "Invalid date",
            "Newest",
        ],
    );
    assert_eq!(
        h.get_by_label("Last success")
            .accesskit_node()
            .data()
            .sort_direction(),
        Some(SortDirection::Ascending)
    );
    h.state_mut().search = "tied".into();
    for dark in [false, true] {
        h.state_mut().dark = dark;
        h.set_size(egui::vec2(640.0, 420.0)).run();
        for header in [
            "Job",
            "Status",
            "Last build",
            "Last success",
            "Last failure",
        ] {
            assert!(
                h.ctx.content_rect().contains_rect(rect(&h, header)),
                "{header}"
            );
        }
        assert!(h.get_all_by_label("Building · Stuck").next().is_some());
        assert!(h.get_all_by_label("—").next().is_some());
        assert!(h.get_all_by_label_contains("00:00:02 UTC").next().is_some());
        assert!(h.query_by_label("2 matching jobs").is_some());
    }
    assert_eq!(h.state().report.as_ref(), Some(&report.report));
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn all_controllers_identifies_duplicate_jobs_and_keeps_actions_on_their_controller() {
    let (desktop, monitor, mut report) = fixture(&[
        (PRIMARY, "job/release/", "Release", Some(5000)),
        (SECONDARY, "job/release/", "Release", Some(7000)),
    ]);
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    h.get_by_role(egui::Role::ComboBox).focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("All controllers").click_accesskit();
    h.run();
    assert!(h.query_by_label("Production CI").is_none());
    h.get_by_label("Last success").click_accesskit();
    h.run();
    let mut releases: Vec<_> = h.get_all_by_label("Release").collect();
    releases.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    assert_eq!(releases.len(), 2);
    assert_eq!(
        releases[0].accesskit_node().data().description(),
        Some(SECONDARY)
    );
    assert_eq!(
        releases[1].accesskit_node().data().description(),
        Some(PRIMARY)
    );
    releases[0].focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.get_by_label("Close job details").is_focused());
    report
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_successful_build
        .as_mut()
        .unwrap()
        .timestamp = Some(9000);
    report.report.jobs.values_mut().next_back().unwrap().error =
        Some(rusty_jenkins_tray::polling::PollError::Read(
            rusty_jenkins_tray::jenkins::ReadError::Transport,
        ));
    monitor.borrow_mut().updates.push(report);
    let ctx = h.ctx.clone();
    h.state_mut().tick(&ctx, 125);
    h.run();
    assert!(h.get_by_label("Close job details").is_focused());
    assert!(h.query_by_label("Stale · Read(Transport)").is_some());
    assert!(
        h.query_by_label("https://ci2.example/job/release/")
            .is_some()
    );
    assert!(
        h.query_by_label("https://ci.example/job/release/")
            .is_none()
    );
    h.key_press(egui::Key::Space);
    h.run();
    assert!(h.query_by_label("Close job details").is_none());
    let owner = h
        .get_all_by_label("Release")
        .find(|job| job.accesskit_node().data().description() == Some(SECONDARY))
        .unwrap();
    assert!(owner.is_focused());
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn focused_table_job_reveals_its_new_position_after_an_observed_refresh() {
    let names: Vec<_> = (0..40)
        .map(|job| (format!("job/item-{job:02}/"), format!("Item {job:02}")))
        .collect();
    let jobs: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(index, (path, name))| {
            (
                PRIMARY,
                path.as_str(),
                name.as_str(),
                Some(50_000 - index as u64 * 1000),
            )
        })
        .collect();
    let (desktop, monitor, mut report) = fixture(&jobs);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    h.get_by_label("Last success").click_accesskit();
    h.run();
    let header = h.get_by_label("Last success").rect();
    assert!(h.query_by_label("Item 39").is_none());
    h.get_by_label("Item 00").focus();
    h.run();
    assert!(h.get_by_label("Item 00").is_focused());
    report
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_successful_build
        .as_mut()
        .unwrap()
        .timestamp = None;
    monitor.borrow_mut().updates.push(report.clone());
    let ctx = h.ctx.clone();
    h.state_mut().tick(&ctx, 125);
    h.run();
    assert!(h.get_by_label("Item 00").is_focused());
    assert!(
        h.ctx
            .content_rect()
            .contains_rect(h.get_by_label("Item 00").rect())
    );
    assert_eq!(h.get_by_label("Last success").rect(), header);
    assert!(h.query_by_label("40 matching jobs").is_some());
    h.key_press(egui::Key::ArrowUp);
    h.run();
    assert!(h.get_by_label("Item 39").is_focused());
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert!(h.get_by_label("Item 00").is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(
        h.query_by_label("https://ci.example/job/item-00/")
            .is_some()
    );

    report.report.jobs.pop_first();
    monitor.borrow_mut().updates.push(report);
    h.state_mut().tick(&ctx, 250);
    h.run();
    assert!(h.query_by_label("Job details").is_none());
    assert!(h.query_by_label("39 matching jobs").is_some());
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn an_open_table_menu_tracks_the_job_through_a_refresh_and_reorder() {
    let names: Vec<_> = (0..24)
        .map(|job| (format!("job/item-{job:02}/"), format!("Item {job:02}")))
        .collect();
    let jobs: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(index, (path, name))| {
            (
                PRIMARY,
                path.as_str(),
                name.as_str(),
                Some(50_000 - index as u64 * 1000),
            )
        })
        .collect();
    let (desktop, monitor, mut report) = fixture(&jobs);
    let mut h = Harness::builder().with_size([640.0, 420.0]).build_ui_state(
        |ui, (desktop, opened): &mut (Desktop, Vec<String>)| {
            desktop.show(ui);
            ui.ctx().output_mut(|output| {
                output.commands.retain(|command| {
                    if let egui::OutputCommand::OpenUrl(url) = command {
                        opened.push(url.url.clone());
                        false
                    } else {
                        true
                    }
                });
            });
        },
        (desktop, Vec::new()),
    );
    h.get_by_label("Last success").click_accesskit();
    h.run();
    assert!(h.query_by_label("Item 23").is_none());
    h.get_by_label("Item 00").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
    h.run();
    assert!(h.query_by_label("Open project").is_some());
    report
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .last_successful_build
        .as_mut()
        .unwrap()
        .timestamp = None;
    monitor.borrow_mut().updates.push(report);
    let ctx = h.ctx.clone();
    h.state_mut().0.tick(&ctx, 125);
    h.run();
    assert!(h.get_by_label("Item 23").rect().top() < h.get_by_label("Item 00").rect().top());
    h.get_by_label("Open project").click_accesskit();
    h.run();
    assert_eq!(h.state().1, ["https://ci.example/job/item-00/"]);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn table_title_double_click_uses_the_same_jenkins_destination_as_its_actions() {
    let (desktop, monitor, _) = fixture(&[(PRIMARY, "job/a/", "Build and test", Some(3000))]);
    let mut h = navigation_harness_for_desktop(desktop, |_, _| {});
    h.set_size(egui::vec2(640.0, 420.0)).run();
    h.get_by_label("Build and test").click();
    h.run();
    assert!(h.query_by_label("Close job details").is_some());
    assert!(h.state().1.is_empty());
    let title_under_details = h
        .get_all_by_label("Build and test")
        .find(|node| node.accesskit_node().data().description() == Some(PRIMARY))
        .unwrap();
    title_under_details.click();
    h.run();
    assert_eq!(h.state().1, ["https://ci.example/job/a/123/console"]);
    let report = h.state_mut().0.report.as_mut().unwrap();
    let (mut key, view) = report.jobs.pop_first().unwrap();
    key.relative_url = "https://unrelated.example/job/a/".into();
    report.jobs.insert(key, view);
    h.run_steps(30);
    assert!(h.query_by_label("Close job details").is_none());
    h.get_by_label("Build and test").click();
    h.run();
    assert!(
        h.get_by_label("Open project")
            .accesskit_node()
            .is_disabled()
    );
    h.get_all_by_label("Build and test")
        .find(|node| node.accesskit_node().data().description() == Some(PRIMARY))
        .unwrap()
        .click();
    h.run();
    assert_eq!(h.state().1.len(), 1);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn table_keeps_retained_build_and_stale_text_readable_at_minimum_width() {
    let (desktop, monitor, _) = fixture(&[(PRIMARY, "job/a/", "Build and test", Some(3000))]);
    let mut h = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    monitor.borrow_mut().fail = true;
    let ctx = h.ctx.clone();
    h.state_mut().tick(&ctx, 125);
    h.run();
    h.get_by_label("Build and test").focus();
    h.run();

    assert!(h.query_by_label("Building · Stale").is_some());
    assert!(h.query_by_label("Stuck").is_none());
    assert!(h.output().shapes.iter().any(|clip| {
        matches!(&clip.shape, egui::Shape::Text(text)
            if text.galley.text() == "Building · Stale"
                && clip.clip_rect.contains_rect(text.visual_bounding_rect()))
    }));
    h.input_mut().focused = false;
    h.run();
    h.input_mut().focused = true;
    h.get_by_label("Build and test").click_accesskit();
    h.run();
    assert!(h.query_by_label("Stale").is_some());
    assert!(h.query_by_label("Close job details").is_some());
}

#[test]
fn large_card_lists_cull_offscreen_rows_and_keep_the_match_count() {
    use rusty_jenkins_tray::config::MonitorLayout;

    let names: Vec<_> = (0..60)
        .map(|job| (format!("job/item-{job:02}/"), format!("Item {job:02}")))
        .collect();
    let jobs: Vec<_> = names
        .iter()
        .map(|(path, name)| (PRIMARY, path.as_str(), name.as_str(), None))
        .collect();
    for layout in [MonitorLayout::Detailed, MonitorLayout::Compact] {
        let (mut desktop, monitor, mut report) = fixture(&jobs);
        desktop.configuration.set_monitor_layout(layout);
        let mut h = Harness::builder()
            .with_size([960., 680.])
            .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
        assert!(h.query_by_label("Item 00").is_some());
        assert!(h.query_by_label("Item 59").is_none());
        assert!(h.query_by_label("60 matching jobs").is_some());
        h.get_by_label("Item 00").focus();
        h.run();
        assert!(h.get_by_label("Item 00").is_focused());
        h.state_mut().search = "Item 59".into();
        h.run();
        assert!(h.query_by_label("Item 59").is_some());
        assert!(h.query_by_label("1 matching job").is_some());
        let (mut key, view) = report.report.jobs.pop_last().unwrap();
        key.controller = "https://archived.example/".into();
        report.report.jobs.insert(key, view);
        monitor.borrow_mut().updates.push(report);
        let ctx = h.ctx.clone();
        h.state_mut().tick(&ctx, 125);
        h.run();
        assert!(h.query_by_label("0 matching jobs").is_some());
        assert!(h.query_by_label("Item 59").is_none());
        assert_eq!(monitor.borrow().refreshes, 0);
    }
}

#[test]
fn other_table_headers_activate_and_status_text_retains_independent_cues() {
    let (desktop, monitor, mut report) = fixture(&[
        (PRIMARY, "job/a/", "Zeta", Some(5000)),
        (PRIMARY, "job/b/", "Alpha", Some(2000)),
        (PRIMARY, "job/c/", "Beta", Some(3000)),
    ]);
    let mut jobs = report.report.jobs.values_mut();
    let running = jobs.next().unwrap().snapshot.as_mut().unwrap();
    running.queue_item = None;
    running.display_name = Some("Release candidate".into());
    let stale = jobs.next().unwrap();
    stale.error = Some(rusty_jenkins_tray::polling::PollError::Read(
        rusty_jenkins_tray::jenkins::ReadError::Transport,
    ));
    let healthy = jobs.next().unwrap().snapshot.as_mut().unwrap();
    healthy.color = "blue".into();
    healthy.last_build.as_mut().unwrap().building = Some(false);
    healthy.queue_item = None;
    monitor.borrow_mut().updates.push(report);
    let mut h = Harness::new_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    let ctx = h.ctx.clone();
    h.state_mut().tick(&ctx, 125);
    h.run();
    assert!(h.get_all_by_label("Building").next().is_some());
    assert!(h.get_all_by_label("Stale").next().is_some());
    assert!(h.get_all_by_label("Successful").next().is_some());

    for (header, first_ascending, first_descending) in [
        ("Job", "Alpha", "Zeta"),
        ("Status", "Beta", "Zeta"),
        ("Last build", "Alpha", "Zeta"),
        ("Last failure", "Zeta", "Zeta"),
    ] {
        h.get_by_label(header).click_accesskit();
        h.run();
        let initial = h
            .get_by_label(header)
            .accesskit_node()
            .data()
            .sort_direction()
            .unwrap();
        h.get_by_label(header).focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();
        let reversed = h
            .get_by_label(header)
            .accesskit_node()
            .data()
            .sort_direction()
            .unwrap();
        assert_ne!(initial, reversed);
        let first = if reversed == SortDirection::Ascending {
            first_ascending
        } else {
            first_descending
        };
        for other in ["Alpha", "Beta", "Zeta"]
            .into_iter()
            .filter(|other| other != &first)
        {
            assert!(
                h.get_by_label(first).rect().top() < h.get_by_label(other).rect().top(),
                "{header}: {first} before {other}"
            );
        }
    }
    h.state_mut()
        .configuration
        .set_show_project_display_names(true);
    h.state_mut().search = "cANDIDATE".into();
    h.run();
    assert!(h.query_by_label("Release candidate").is_some());
    assert!(h.query_by_label("Zeta").is_none());
    assert!(h.query_by_label("1 matching job").is_some());
    assert_eq!(monitor.borrow().refreshes, 0);
}
