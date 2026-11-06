use super::*;
use rusty_jenkins_tray::desktop::{
    instance::InstanceGuard,
    settings::{ControllerSettings, configuration_path},
};

#[test]
fn desktop_save_quit_and_reload_survive_process_and_working_directory_changes() {
    for explicit in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let other_working_directory = root.path().join("other-working-directory");
        std::fs::create_dir(&other_working_directory).unwrap();
        for stage in ["save", "reload"] {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "settings_restart::restart_child", "--nocapture"])
                .env("RUSTY_RESTART_FIXTURE_ROOT", root.path())
                .env("RUSTY_RESTART_FIXTURE_STAGE", stage)
                .env("RUSTY_RESTART_FIXTURE_EXPLICIT", explicit.to_string())
                .current_dir(if stage == "save" {
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                } else {
                    &other_working_directory
                })
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{stage} child failed: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                String::from_utf8_lossy(&output.stdout).contains("1 passed"),
                "child filter must execute the restart test, not silently run zero tests"
            );
        }
    }
}

#[test]
fn restart_child() {
    let Some(root) = std::env::var_os("RUSTY_RESTART_FIXTURE_ROOT") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    let explicit = (std::env::var("RUSTY_RESTART_FIXTURE_EXPLICIT").unwrap() == "true")
        .then(|| root.join("override.json"));
    let path = configuration_path(explicit.as_deref(), Some(&root)).unwrap();
    let guard = InstanceGuard::acquire(&path).unwrap().unwrap();
    let loaded = load_configuration(Some(guard.configuration_path())).unwrap();
    let settings = ControllerSettings::open(guard.configuration_path()).unwrap();
    assert_eq!(loaded, *settings.configuration());
    let stage = std::env::var("RUSTY_RESTART_FIXTURE_STAGE").unwrap();
    let (mut desktop, monitor, _) = setup(loaded);
    desktop.settings = Some(settings);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    harness.get_by_label("Settings").click();
    harness.run();
    if stage == "save" {
        harness.get_by_label("Server name").click();
        harness
            .get_by_label("Server name")
            .type_text("Restart fixture");
        harness.get_by_label("Server URL").click();
        harness
            .get_by_label("Server URL")
            .type_text("https://restart-fixture.invalid/jenkins/");
        harness.run();
        harness.get_by_label("Save server").click();
        harness.run();
    }
    assert_eq!(harness.state().configuration.servers().len(), 1);
    assert!(harness.query_by_label("Restart fixture").is_some());
    assert_eq!(
        load_configuration(Some(&path)).unwrap(),
        harness.state().configuration
    );
    assert!(
        harness
            .state()
            .configuration
            .servers()
            .values()
            .all(|server| server.selected.is_empty())
    );
    harness.get_by_label("Back to monitor").click();
    harness.run();
    harness.get_by_label("Quit").click();
    harness.run();
    monitor.borrow_mut().finished = true;
    harness.state_mut().tick(&egui::Context::default(), 0);
    assert!(harness.state().closed);
}

#[test]
fn saved_unmonitored_servers_are_visible_before_reports_and_under_search() {
    let mut configuration = config();
    configuration
        .add_server("https://waiting.invalid/jenkins/", "Saved waiting server")
        .unwrap();
    let original = configuration.clone();
    let (desktop, _, _) = setup(configuration);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Desktop| state.show(ui), desktop);
    assert!(harness.query_by_label("Saved waiting server").is_some());
    assert!(
        harness
            .query_by_label("https://waiting.invalid/jenkins/")
            .is_some()
    );
    assert!(
        harness
            .query_by_label("Saved server · no projects selected")
            .is_some()
    );
    assert!(
        harness
            .query_by_label("Choose projects in Settings to start monitoring.")
            .is_some()
    );
    assert!(harness.query_by_label("Production CI").is_none());
    harness.state_mut().search = "no job can match this".into();
    harness.run();
    assert!(harness.query_by_label("Saved waiting server").is_some());
    assert!(
        harness
            .query_by_label("No jobs match your search.")
            .is_some()
    );
    harness.state_mut().report = Some(update(0).report);
    harness.run();
    assert!(harness.query_by_label("Saved waiting server").is_some());
    assert!(harness.query_by_label("Production CI").is_none());
    harness.state_mut().search.clear();
    harness.run();
    assert!(harness.query_by_label("Saved waiting server").is_some());
    assert!(harness.query_by_label("Production CI").is_some());
    assert_eq!(harness.state().configuration, original);
}
