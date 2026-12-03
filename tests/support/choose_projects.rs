use super::*;
use rusty_jenkins_tray::{
    config::ConfigStore,
    desktop::{
        projects::{DiscoverySource, DiscoveryWorker, ProjectsError},
        settings::ControllerSettings,
    },
};

const ALPHA: &str = "https://ci.example/alpha/";
const BETA: &str = "https://ci.example/beta/";

struct Projects;

impl DiscoverySource for Projects {
    fn discover(
        &mut self,
        controller: &str,
        _: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        let name = if controller == ALPHA {
            "Alpha job"
        } else {
            "Beta job"
        };
        Ok(vec![DiscoveredJob {
            path: vec![name.into()],
            job: JobEntry {
                name: name.into(),
                url: format!("{controller}job/demo/"),
                class: None,
                color: None,
            },
        }])
    }
}

#[test]
fn choose_projects_routes_to_the_saved_controller_and_focuses_search() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|config| {
            config.add_server(ALPHA, "Alpha")?;
            config.add_server(BETA, "Beta")?;
            Ok(())
        })
        .unwrap();
    let saved = std::fs::read(&path).unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    let mut settings = ControllerSettings::open(&path).unwrap();
    settings.select(ALPHA);
    settings.attach_discovery(DiscoveryWorker::spawn(Box::new(Projects)));
    desktop.settings = Some(settings);

    let mut harness = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    visit_category(&mut harness, "Notifications");
    let choose = harness.get_by_label("Choose projects for Beta");
    assert!(!choose.accesskit_node().is_disabled());
    choose.focus();
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(harness.state().settings_open);
    assert_eq!(harness.state().settings.as_ref().unwrap().url, BETA);
    let search = harness.get_by_label("Search projects");
    assert!(search.is_focused());
    assert!(harness.ctx.content_rect().contains_rect(search.rect()));
    search.type_text("beta");
    harness.run();
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while harness.state().settings.as_ref().unwrap().loading {
        assert!(std::time::Instant::now() < deadline);
        harness
            .state_mut()
            .settings
            .as_mut()
            .unwrap()
            .poll_projects();
        std::thread::yield_now();
    }
    harness.run();
    assert!(harness.query_by_label("Beta job").is_some());
    assert!(harness.query_by_label("Alpha job").is_none());
    assert_eq!(
        harness.state().settings.as_ref().unwrap().projects()[0]
            .job
            .url,
        format!("{BETA}job/demo/")
    );
    assert_eq!(
        harness.state().settings.as_ref().unwrap().project_search,
        "beta"
    );
    harness.get_by_label("Back to monitor").click();
    harness.run();
    assert!(!harness.state().settings_open);
    assert_eq!(monitor.borrow().refreshes, 0);
    assert_eq!(std::fs::read(&path).unwrap(), saved);
}

#[test]
fn choose_projects_is_unavailable_without_a_settings_store() {
    let mut configuration = Configuration::default();
    configuration.add_server(BETA, "Beta").unwrap();
    let (desktop, monitor, _) = setup(configuration);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    let choose = harness.get_by_label("Choose projects for Beta");
    assert!(choose.accesskit_node().is_disabled());
    choose.click_accesskit();
    harness.run();
    assert!(!harness.state().settings_open);
    assert_eq!(monitor.borrow().refreshes, 0);
}

#[test]
fn manage_projects_routes_from_collapsed_and_filtered_groups() {
    let primary = "https://ci.example/";
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    let beta = Projects.discover(BETA, &|| false).unwrap();
    store
        .update(|configuration| {
            *configuration = config();
            configuration.add_server(BETA, "Production CI")?;
            configuration.set_selected(BETA, &beta, true)?;
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(store.config().clone());
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    let mut observation = update(0);
    let mut beta_view = observation.report.jobs.values().next().unwrap().clone();
    beta_view.path = vec!["Beta job".into()];
    observation.report.jobs.insert(
        JobKey {
            controller: BETA.into(),
            relative_url: "job/demo/".into(),
        },
        beta_view,
    );
    monitor.borrow_mut().updates.push(observation);
    desktop.tick(&egui::Context::default(), 0);
    let mut harness = Harness::builder()
        .with_size([640.0, 420.0])
        .build_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);

    harness
        .get_all_by_label("Production CI")
        .find(|node| node.accesskit_node().data().description() == Some(primary))
        .unwrap()
        .click_accesskit();
    harness.run();
    assert!(harness.query_by_label("Platform / API").is_none());

    for (layout, endpoint) in [("Detailed", primary), ("Compact", BETA), ("Table", BETA)] {
        if endpoint == BETA {
            harness.state_mut().search = "beta job".into();
            harness.get_by_label(layout).click_accesskit();
            harness.run();
            assert_eq!(
                harness
                    .get_all_by_label("Manage projects for Production CI")
                    .count(),
                1
            );
        }
        let configuration = harness.state().configuration.clone();
        let saved = std::fs::read(&path).unwrap();
        visit_category(&mut harness, "General");
        let manage = harness
            .get_all_by_label("Manage projects for Production CI")
            .find(|node| node.accesskit_node().data().description() == Some(endpoint))
            .expect("the visible controller heading offers its own project picker");
        assert!(harness.ctx.content_rect().contains_rect(manage.rect()));
        manage.focus();
        harness.run();
        harness.key_press(egui::Key::Enter);
        harness.run();
        assert!(harness.state().settings_open);
        assert_eq!(harness.state().settings.as_ref().unwrap().url, endpoint);
        let search = harness.get_by_label("Search projects");
        assert!(search.is_focused());
        assert!(harness.ctx.content_rect().contains_rect(search.rect()));
        harness.get_by_label("Back to monitor").click();
        harness.run();
        assert!(harness.query_by_label("Platform / API").is_none());
        assert_eq!(harness.state().configuration, configuration);
        assert_eq!(std::fs::read(&path).unwrap(), saved);
    }
    assert_eq!(monitor.borrow().refreshes, 0);
}

fn visit_category(harness: &mut Harness<Desktop>, category: &str) {
    harness.get_by_label("Settings").click_accesskit();
    harness.run();
    harness.get_by_label(category).click_accesskit();
    harness.run();
    assert!(harness.query_by_label("Save server").is_none());
    harness.get_by_label("Back to monitor").click();
    harness.run();
}

#[test]
fn reopening_the_same_project_picker_preserves_connection_drafts() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut editor = ControllerSettings::open(&path).unwrap();
    editor.name = "Beta".into();
    editor.url = BETA.into();
    editor.save().unwrap();
    let (mut desktop, monitor, _) = setup(editor.configuration().clone());
    editor.name = "Draft name".into();
    editor.url = "https://uncommitted.example/".into();
    editor.project_search = "existing search".into();
    desktop.settings = Some(editor);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);

    harness.get_by_label("Choose projects for Beta").click();
    harness.run();
    assert!(harness.state().settings_open);
    let settings = harness.state().settings.as_ref().unwrap();
    assert_eq!(settings.name, "Draft name");
    assert_eq!(settings.url, "https://uncommitted.example/");
    assert_eq!(settings.project_search, "existing search");
    assert!(settings.configuration().servers().contains_key(BETA));
    assert_eq!(monitor.borrow().refreshes, 0);
}
