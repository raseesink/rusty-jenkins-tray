use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore},
    desktop::{
        projects::{DiscoverySource, DiscoveryWorker, ProjectsError},
        settings::{ControllerSettings, SettingsError},
    },
    jenkins::{DiscoveredJob, DiscoveryError, JobEntry},
};
use std::time::{Duration, Instant};
fn job(base: &str, name: &str) -> DiscoveredJob {
    DiscoveredJob {
        path: vec!["Platform".into(), name.into()],
        job: JobEntry {
            name: name.into(),
            url: format!("{base}job/{name}/"),
            class: None,
            color: Some("blue".into()),
        },
    }
}
struct Source {
    result: Result<Vec<DiscoveredJob>, ProjectsError>,
}
impl DiscoverySource for Source {
    fn discover(
        &mut self,
        _: &str,
        _: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        self.result.clone()
    }
}
fn ready(editor: &mut ControllerSettings, result: Result<Vec<DiscoveredJob>, ProjectsError>) {
    editor.attach_discovery(DiscoveryWorker::spawn(Box::new(Source { result })));
}
fn wait(editor: &mut ControllerSettings) {
    let until = Instant::now() + Duration::from_secs(3);
    while editor.loading {
        editor.poll_projects();
        assert!(Instant::now() < until);
        std::thread::yield_now();
    }
}
fn store(path: &std::path::Path) {
    let mut store = ConfigStore::open(path).unwrap();
    store
        .update(|c| {
            c.add_server("https://ci.example/", "Production")?;
            c.add_server("https://other.example/", "Other")?;
            c.set_selected(
                "https://ci.example/",
                &[job("https://ci.example/", "Missing")],
                true,
            )
        })
        .unwrap();
}
#[test]
fn widgets_filter_select_persist_and_retain_absent_choices() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    store(&path);
    let mut editor = ControllerSettings::open(&path).unwrap();
    ready(
        &mut editor,
        Ok(vec![
            job("https://ci.example/", "API"),
            job("https://ci.example/", "Web"),
        ]),
    );
    editor.select("https://ci.example/");
    wait(&mut editor);
    assert_eq!(editor.projects().len(), 2);
    let mut harness = Harness::new_ui_state(
        |ui, state: &mut ControllerSettings| {
            state.show(ui);
        },
        editor,
    );
    assert!(
        harness
            .query_by_label("Saved · unavailable in discovery")
            .is_some()
    );
    harness.get_by_label("Search projects").click();
    harness.get_by_label("Search projects").type_text("aPi");
    harness.run();
    assert!(harness.query_by_label("Platform / Web").is_none());
    harness.get_by_label("Select visible").click();
    harness.run();
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().servers()["https://ci.example/"]
            .selected
            .len(),
        2
    );
    harness.get_by_label("Deselect visible").click();
    harness.run();
    harness.get_by_label("Platform / API").click();
    harness.run();
    harness.state_mut().project_search = "nomatch".into();
    harness.run();
    assert!(
        harness
            .query_by_label("No projects match your search.")
            .is_some()
    );
    harness.state_mut().project_search.clear();
    harness.run();
    harness.get_by_label("Platform / Missing").click();
    harness.run();
    assert_eq!(
        harness.state().configuration().servers()["https://ci.example/"]
            .selected
            .len(),
        1
    );
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    harness.get_by_label("Platform / API").click();
    harness.run();
    harness.get_by_label("Clear all choices").click();
    harness.run();
    assert_eq!(
        harness.state().configuration().servers()["https://ci.example/"]
            .selected
            .len(),
        1
    );
    assert!(
        harness
            .query_by_label("Unable to save settings. Check the settings file and try again.")
            .is_some()
    );
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, bytes).unwrap();
    harness.get_by_label("Clear all choices").click();
    harness.run();
    assert!(
        ConfigStore::open(&path).unwrap().config().servers()["https://ci.example/"]
            .selected
            .is_empty()
    );
    harness.get_by_label("Reload projects").click();
    harness.run();
    wait(harness.state_mut());
    harness.run();
    harness.get_by_label("Cancel discovery").click();
    harness.run();
}
#[test]
fn empty_failure_and_storage_failure_do_not_erase_saved_selection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    store(&path);
    for result in [
        Ok(vec![]),
        Err(ProjectsError::Discovery(DiscoveryError::LimitExceeded)),
    ] {
        let mut editor = ControllerSettings::open(&path).unwrap();
        ready(&mut editor, result);
        editor.select("https://ci.example/");
        wait(&mut editor);
        assert_eq!(
            editor.configuration().servers()["https://ci.example/"]
                .selected
                .len(),
            1
        );
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert_eq!(
            editor.select_projects(&[job("https://ci.example/", "Missing")], false),
            Err(SettingsError::Configuration(ConfigError::Storage))
        );
        assert_eq!(
            editor.clear_projects(),
            Err(SettingsError::Configuration(ConfigError::Storage))
        );
        std::fs::remove_dir(&path).unwrap();
        store(&path);
        let harness = Harness::new_ui_state(
            |ui, state: &mut ControllerSettings| {
                state.show(ui);
            },
            editor,
        );
        assert!(
            harness
                .query_by_label("Saved · unavailable in discovery")
                .is_some()
        );
    }
    let mut editor = ControllerSettings::open(&path).unwrap();
    ready(&mut editor, Ok(vec![]));
    editor.select("https://other.example/");
    wait(&mut editor);
    let harness = Harness::new_ui_state(
        |ui, state: &mut ControllerSettings| {
            state.show(ui);
        },
        editor,
    );
    assert!(harness.query_by_label("No projects found.").is_some());
}
#[test]
fn missing_controller_and_optional_worker_lifecycle_are_explicit() {
    let dir = tempfile::tempdir().unwrap();
    let mut editor = ControllerSettings::open(&dir.path().join("settings.json")).unwrap();
    assert_eq!(
        editor.select_projects(&[], true),
        Err(SettingsError::Configuration(ConfigError::UnknownServer))
    );
    assert_eq!(
        editor.clear_projects(),
        Err(SettingsError::Configuration(ConfigError::UnknownServer))
    );
    editor.reload_projects();
    editor.cancel_projects();
    editor.poll_projects();
    editor.stop_discovery();
    assert!(editor.discovery_finished());
    editor.join_discovery().unwrap();
    editor.name = "CI".into();
    editor.url = "https://ci.example/".into();
    editor.save().unwrap();
    let (mut worker, updates) = DiscoveryWorker::spawn(Box::new(Source { result: Ok(vec![]) }));
    worker.stop();
    worker.join().unwrap();
    editor.attach_discovery((worker, updates));
    editor.reload_projects();
    assert!(editor.discovery_error.is_some());
    editor.poll_projects();
    editor.stop_discovery();
    editor.join_discovery().unwrap();
}
