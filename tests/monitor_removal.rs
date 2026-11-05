use rusty_jenkins_tray::{
    config::{ConfigStore, Configuration},
    desktop::settings::ControllerSettings,
    jenkins::{DiscoveredJob, JobEntry},
    polling::JobKey,
};
fn job(base: &str, relative: &str, name: &str) -> DiscoveredJob {
    DiscoveredJob {
        path: vec!["Team".into(), name.into()],
        job: JobEntry {
            name: name.into(),
            url: format!("{base}{relative}"),
            class: None,
            color: None,
        },
    }
}
fn fixture(path: &std::path::Path) -> (Configuration, JobKey, DiscoveredJob) {
    let mut c = Configuration::default();
    let a = c.add_server("https://ci.example/jenkins/", "CI").unwrap();
    let b = c.add_server("https://other.example/", "Other").unwrap();
    c.set_selected(
        &a,
        &[
            job(&a, "job/team/job/feature%2Fmain/", "feature/main"),
            job(&a, "job/keep/", "Keep"),
        ],
        true,
    )
    .unwrap();
    let other = job(&b, "job/team/job/feature%2Fmain/", "Other");
    c.set_selected(&b, std::slice::from_ref(&other), true)
        .unwrap();
    let mut store = ConfigStore::open(path).unwrap();
    store
        .update(|config| {
            *config = c.clone();
            Ok(())
        })
        .unwrap();
    (
        c,
        JobKey {
            controller: a,
            relative_url: "job/team/job/feature%2Fmain/".into(),
        },
        other,
    )
}
#[test]
fn saved_card_identity_is_removed_without_changing_other_server_drafts_or_preferences() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (original, key, other) = fixture(&path);
    let mut settings = ControllerSettings::open(&path).unwrap();
    assert!(settings.select("https://other.example/"));
    settings.name = "Unsaved name".into();
    settings.url = "https://draft.example/".into();
    settings.project_search = "pending search".into();
    assert!(settings.projects().is_empty()); // No discovery is needed to remove a saved job.
    assert_eq!(settings.stop_monitoring(&key), Ok(true));
    assert_eq!(settings.name, "Unsaved name");
    assert_eq!(settings.url, "https://draft.example/");
    assert_eq!(settings.project_search, "pending search");
    let saved = ConfigStore::open(&path).unwrap();
    assert!(
        !saved.config().servers()[&key.controller]
            .selected
            .contains_key(&key.relative_url)
    );
    assert!(
        saved.config().servers()[&key.controller]
            .selected
            .contains_key("job/keep/")
    );
    assert_eq!(
        saved.config().servers()["https://other.example/"],
        original.servers()["https://other.example/"]
    );
    assert_eq!(saved.config().notifications(), original.notifications());
    assert_eq!(saved.config().delivery(), original.delivery());
    settings.select_projects(&[other], false).unwrap();
    assert!(
        settings.configuration().servers()["https://other.example/"]
            .selected
            .is_empty()
    );
}
#[test]
fn absent_targets_do_not_rewrite_bytes_and_save_failure_preserves_selection_for_retry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (_, key, _) = fixture(&path);
    let mut settings = ControllerSettings::open(&path).unwrap();
    let committed = settings.configuration().clone();
    let mut bytes = b"\n  ".to_vec();
    bytes.extend(std::fs::read(&path).unwrap());
    std::fs::write(&path, &bytes).unwrap();
    for missing in [
        JobKey {
            controller: key.controller.clone(),
            relative_url: "job/missing/".into(),
        },
        JobKey {
            controller: "https://foreign.example/".into(),
            relative_url: key.relative_url.clone(),
        },
    ] {
        assert_eq!(settings.stop_monitoring(&missing), Ok(false));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(settings.stop_monitoring(&key).is_err());
    assert_eq!(settings.configuration(), &committed);
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(settings.stop_monitoring(&key), Ok(true));
    let saved = std::fs::read(&path).unwrap();
    assert_eq!(settings.stop_monitoring(&key), Ok(false));
    assert_eq!(std::fs::read(&path).unwrap(), saved);
}
