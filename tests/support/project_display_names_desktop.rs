use super::*;
#[test]
fn enabled_friendly_leaf_preserves_hierarchy_raw_path_and_search() {
    for dark in [false, true] {
        let mut c = config();
        c.set_show_project_display_names(true);
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        rusty_jenkins_tray::config::ConfigStore::open(&path)
            .unwrap()
            .update(|saved| {
                *saved = c.clone();
                Ok(())
            })
            .unwrap();
        let (mut desktop, monitor, _) = setup(c);
        desktop.settings =
            Some(rusty_jenkins_tray::desktop::settings::ControllerSettings::open(&path).unwrap());
        desktop.dark = dark;
        let mut report = update(0);
        report
            .report
            .jobs
            .values_mut()
            .next()
            .unwrap()
            .snapshot
            .as_mut()
            .unwrap()
            .display_name = Some("  Payments / Déploiement  ".into());
        monitor.borrow_mut().updates.push(report);
        desktop.tick(&egui::Context::default(), 0);
        let mut h = Harness::builder()
            .with_size([640.0, 420.0])
            .build_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
        assert!(
            h.query_by_label("Platform / Payments / Déploiement")
                .is_some(),
            "friendly title is missing"
        );
        assert!(h.query_by_label("Project path: Platform / API").is_some());
        for query in ["pAyMeNts", "pLAtFoRm / aPi", "déploiement"] {
            h.state_mut().search = query.into();
            h.run();
            assert!(
                h.query_by_label("Platform / Payments / Déploiement")
                    .is_some()
            );
        }
        h.state_mut().search = "unmatched".into();
        h.run();
        assert!(
            h.query_by_label("Platform / Payments / Déploiement")
                .is_none()
        );
        h.state_mut().search.clear();
        h.run();
        for enabled in [false, true] {
            h.get_by_label("Settings").click();
            h.run();
            h.get_by_label("General").click_accesskit();
            h.run();
            h.get_by_label("Use Jenkins project display names")
                .scroll_to_me();
            h.run();
            let rect = h.get_by_label("Use Jenkins project display names").rect();
            assert!(rect.top() >= 0.0 && rect.bottom() <= 420.0);
            h.get_by_label("Use Jenkins project display names").focus();
            h.run();
            h.key_press(egui::Key::Space);
            h.run();
            h.get_by_label("Back to monitor").click();
            h.run();
            assert!(
                h.query_by_label(if enabled {
                    "Platform / Payments / Déploiement"
                } else {
                    "Platform / API"
                })
                .is_some()
            );
            assert_eq!(monitor.borrow().refreshes, 0);
        }
    }
}

#[test]
fn presentation_only_edits_preserve_report_activity_acknowledgement_and_revision() {
    use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    let mut initial = update(0);
    initial
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .display_name = Some("Friendly".into());
    monitor.borrow_mut().updates.push(initial);
    desktop.tick(&egui::Context::default(), 0);
    let mut h = Harness::new_ui_state(|ui, s: &mut Desktop| s.show(ui), desktop);
    h.get_by_label("Acknowledge build").click_accesskit();
    h.run();
    let report = h.state().report.clone();
    let activity = h.state().activity.clone();
    let tray = h.state().status();
    for (show, combined) in [(true, false), (false, true), (true, true)] {
        let settings = h.state_mut().settings.as_mut().unwrap();
        settings.set_show_project_display_names(show).unwrap();
        if combined {
            settings
                .set_automatic_update_checks(!settings.configuration().automatic_update_checks())
                .unwrap();
        }
        h.state_mut().settings_changed(&egui::Context::default());
        h.run();
        assert_eq!(monitor.borrow().refreshes, 0);
        assert_eq!(h.state().report, report);
        assert_eq!(h.state().activity, activity);
        assert_eq!(h.state().status(), tray);
        assert_eq!(h.state().configuration.servers(), store.config().servers());
        assert!(
            h.query_by_label(if show {
                "Platform / Friendly"
            } else {
                "Platform / API"
            })
            .is_some()
        );
    }
    // The same outstanding request revision is still accepted, with missing alias fallback.
    monitor.borrow_mut().updates.push(update(0));
    h.state_mut().tick(&egui::Context::default(), 1);
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
    assert_eq!(h.state().status(), tray);
    // A mixed server edit still follows ordinary publication and requests new polling.
    let s = h.state_mut().settings.as_mut().unwrap();
    s.select("https://ci.example/");
    s.name = "Renamed server".into();
    s.save().unwrap();
    h.state_mut().settings_changed(&egui::Context::default());
    assert_eq!(monitor.borrow().refreshes, 1);
}

#[test]
fn friendly_names_keep_pending_build_identity_and_stale_metadata() {
    use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};
    let (mut h, monitor, started, release) = build_harness(Ok(()));
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    ConfigStore::open(&path)
        .unwrap()
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    h.state_mut().settings = Some(ControllerSettings::open(&path).unwrap());
    let key = update(0).report.jobs.pop_first().unwrap().0;
    h.state_mut().request_build(key.clone()).unwrap();
    assert_eq!(started.recv_timeout(Duration::from_secs(2)).unwrap(), key);
    h.state_mut()
        .settings
        .as_mut()
        .unwrap()
        .set_dark_theme(true)
        .unwrap();
    h.state_mut().settings_changed(&egui::Context::default());
    assert!(h.state().dark);
    assert_eq!(h.state().builds.as_ref().unwrap().pending_key(), Some(&key));
    assert_eq!(monitor.borrow().refreshes, 0);
    h.state_mut()
        .report
        .as_mut()
        .unwrap()
        .jobs
        .get_mut(&key)
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .display_name = Some("Friendly".into());
    h.state_mut()
        .settings
        .as_mut()
        .unwrap()
        .set_show_project_display_names(true)
        .unwrap();
    h.state_mut().settings_changed(&egui::Context::default());
    h.run();
    assert_eq!(h.state().builds.as_ref().unwrap().pending_key(), Some(&key));
    assert_eq!(monitor.borrow().refreshes, 0);
    let view = h
        .state_mut()
        .report
        .as_mut()
        .unwrap()
        .jobs
        .get_mut(&key)
        .unwrap();
    view.error = Some(rusty_jenkins_tray::polling::PollError::Cancelled);
    h.run();
    assert!(h.query_by_label("Platform / Friendly").is_some());
    assert!(h.query_by_label_contains("Stale ·").is_some());
    h.state_mut()
        .report
        .as_mut()
        .unwrap()
        .jobs
        .get_mut(&key)
        .unwrap()
        .snapshot = None;
    h.run();
    assert!(h.query_by_label("Platform / API").is_some());
    assert!(h.query_by_label("Project path: Platform / API").is_none());
    release.send(()).unwrap();
}

#[test]
fn identical_friendly_titles_still_navigate_to_distinct_raw_job_destinations() {
    let mut h = navigation_harness();
    h.state_mut()
        .0
        .configuration
        .set_show_project_display_names(true);
    let job = DiscoveredJob {
        path: vec!["Platform".into(), "Service".into()],
        job: JobEntry {
            name: "Service".into(),
            url: "https://ci.example/job/other/".into(),
            class: None,
            color: None,
        },
    };
    h.state_mut()
        .0
        .configuration
        .set_selected("https://ci.example/", &[job], true)
        .unwrap();
    let mut view = h
        .state()
        .0
        .report
        .as_ref()
        .unwrap()
        .jobs
        .values()
        .next()
        .unwrap()
        .clone();
    view.path = vec!["Platform".into(), "Service".into()];
    view.snapshot.as_mut().unwrap().display_name = Some("Shared".into());
    view.snapshot.as_mut().unwrap().color = "blue".into();
    h.state_mut()
        .0
        .report
        .as_mut()
        .unwrap()
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .display_name = Some("Shared".into());
    h.state_mut().0.report.as_mut().unwrap().jobs.insert(
        JobKey {
            controller: "https://ci.example/".into(),
            relative_url: "job/other/".into(),
        },
        view,
    );
    h.run();
    h.run_steps(30);
    assert_eq!(h.get_all_by_label("Platform / Shared").count(), 2);
    assert!(h.query_by_label("Project path: Platform / API").is_some());
    assert!(
        h.query_by_label("Project path: Platform / Service")
            .is_some()
    );
    for (index, destination) in [
        "https://ci.example/job/api/42/console",
        "https://ci.example/job/other/",
    ]
    .into_iter()
    .enumerate()
    {
        h.get_all_by_label("Platform / Shared")
            .nth(index)
            .unwrap()
            .scroll_to_me();
        h.run();
        h.run_steps(30);
        h.get_all_by_label("Platform / Shared")
            .nth(index)
            .unwrap()
            .click();
        h.run();
        h.get_all_by_label("Platform / Shared")
            .nth(index)
            .unwrap()
            .click();
        h.run();
        assert_eq!(h.state().1.last().unwrap(), destination);
    }
}
