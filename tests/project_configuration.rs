use rusty_jenkins_tray::{
    config::{ConfigError, ConfigStore, Configuration, MonitorLayout},
    jenkins::{DiscoveredJob, JobEntry},
};
use serde_json::json;
use std::{
    fs,
    sync::{
        Arc, Barrier,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

fn job(base: &str, relative: &str, path: &[&str]) -> DiscoveredJob {
    DiscoveredJob {
        path: path.iter().map(|name| (*name).into()).collect(),
        job: JobEntry {
            name: path.last().unwrap_or(&"").to_string(),
            url: format!("{base}{relative}"),
            class: None,
            color: Some("blue".into()),
        },
    }
}

#[test]
fn manages_normalized_controllers_and_preserves_selection_on_relocation() {
    let mut config = Configuration::default();
    let first = config
        .add_server("https://CI.example:443/jenkins", "CI")
        .unwrap();
    assert_eq!(first, "https://ci.example/jenkins/");
    let second = config
        .add_server("https://other.example/", "Other")
        .unwrap();
    config
        .set_selected(
            &first,
            &[job(&first, "job/feature%2Fmain", &["repo", "feature/main"])],
            true,
        )
        .unwrap();
    let moved = config
        .edit_server(&first, "http://localhost:8080/new-context", "Local")
        .unwrap();
    assert!(!config.servers().contains_key(&first));
    assert_eq!(config.servers()[&moved].display_name, "Local");
    assert_eq!(
        config.servers()[&moved].selected["job/feature%2Fmain/"],
        vec!["repo", "feature/main"]
    );
    config.edit_server(&moved, &moved, "Renamed").unwrap();
    assert_eq!(config.servers()[&moved].selected.len(), 1);
    config.remove_server(&moved).unwrap();
    assert_eq!(config.servers().keys().collect::<Vec<_>>(), vec![&second]);
}

#[test]
fn invalid_duplicate_and_unknown_controller_operations_do_not_mutate_configuration() {
    let mut config = Configuration::default();
    let first = config.add_server("https://ci.example/", "First").unwrap();
    let second = config
        .add_server("https://other.example/", "Second")
        .unwrap();
    let before = config.clone();
    assert_eq!(
        config.add_server("https://CI.example:443", "Duplicate"),
        Err(ConfigError::DuplicateServer)
    );
    assert_eq!(
        config.edit_server(&first, &second, "Collision"),
        Err(ConfigError::DuplicateServer)
    );
    for bad in [
        "broken",
        "file:///tmp/a",
        "https://user:secret@ci.example/",
        "https://ci.example/?token=secret",
        "https://ci.example/#secret",
    ] {
        assert_eq!(config.add_server(bad, "Bad"), Err(ConfigError::InvalidUrl));
        assert_eq!(
            config.edit_server(&first, bad, "Bad"),
            Err(ConfigError::InvalidUrl)
        );
        assert_eq!(config.remove_server(bad), Err(ConfigError::InvalidUrl));
    }
    assert_eq!(
        config.edit_server("broken", &second, "Bad"),
        Err(ConfigError::InvalidUrl)
    );
    assert_eq!(
        config.edit_server("https://missing.example/", &first, "Bad"),
        Err(ConfigError::UnknownServer)
    );
    assert_eq!(
        config.remove_server("https://missing.example/"),
        Err(ConfigError::UnknownServer)
    );
    assert_eq!(
        config.clear_selected("https://missing.example/"),
        Err(ConfigError::UnknownServer)
    );
    assert_eq!(
        config.clear_selected("broken"),
        Err(ConfigError::InvalidUrl)
    );
    assert_eq!(
        config.set_selected("https://missing.example/", &[], true),
        Err(ConfigError::UnknownServer)
    );
    assert_eq!(
        config.set_selected("broken", &[], true),
        Err(ConfigError::InvalidUrl)
    );
    assert_eq!(config, before);
}

#[test]
fn individual_bulk_and_clear_selection_remain_independent_by_server() {
    let mut config = Configuration::default();
    let a = config.add_server("https://a.example/", "").unwrap();
    let b = config.add_server("https://b.example/", "B").unwrap();
    let jobs = [job(&a, "job/one/", &["one"]), job(&a, "job/two/", &["two"])];
    config.set_selected(&a, &jobs, true).unwrap();
    config
        .set_selected(&b, &[job(&b, "job/one/", &["one"])], true)
        .unwrap();
    config.set_selected(&a, &jobs[..1], false).unwrap();
    assert_eq!(config.servers()[&a].selected.len(), 1);
    assert!(config.servers()[&a].selected.contains_key("job/two/"));
    config.set_selected(&a, &jobs[..1], true).unwrap();
    config.set_selected(&a, &jobs[..1], true).unwrap();
    assert_eq!(config.servers()[&a].selected.len(), 2);
    config.clear_selected(&a).unwrap();
    assert!(config.servers()[&a].selected.is_empty());
    assert_eq!(config.servers()[&b].selected.len(), 1);
}

#[test]
fn invalid_selection_batches_are_all_or_nothing() {
    let mut config = Configuration::default();
    let base = config
        .add_server("https://ci.example/jenkins/", "CI")
        .unwrap();
    let good = job(&base, "job/good/", &["good"]);
    config
        .set_selected(&base, std::slice::from_ref(&good), true)
        .unwrap();
    let before = config.clone();
    for bad in [
        job("https://other.example/", "job/a/", &["a"]),
        job(&base, "../outside/", &["a"]),
        job(&base, "", &["root"]),
        job(&base, "job/a/", &[]),
        job(&base, "job/a/", &["a", ""]),
        job(&base, "job/a/?token=secret", &["a"]),
    ] {
        for selected in [false, true] {
            assert!(
                config
                    .set_selected(&base, &[good.clone(), bad.clone()], selected)
                    .is_err()
            );
            assert_eq!(config, before);
        }
    }
}

#[test]
fn successful_updates_are_immediately_persisted_and_survive_restart() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("nested/settings/config.json");
    let mut store = ConfigStore::open(&path).unwrap();
    assert!(store.config().servers().is_empty());
    assert!(!path.exists());
    let a = store
        .update(|config| config.add_server("https://a.example/jenkins", "A"))
        .unwrap();
    let b = store
        .update(|config| config.add_server("http://b.example/", "B"))
        .unwrap();
    store
        .update(|config| {
            config.set_selected(&a, &[job(&a, "job/repo/job/main", &["repo", "main"])], true)?;
            config.set_selected(&b, &[job(&b, "job/main/", &["main"])], true)
        })
        .unwrap();
    assert_eq!(ConfigStore::open(&path).unwrap().config(), store.config());
    let document: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(document["version"], 2);
    assert_eq!(document["servers"].as_array().unwrap().len(), 2);
    store.update(|config| config.remove_server(&b)).unwrap();
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().servers().len(),
        1
    );
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn rejected_store_mutations_preserve_memory_and_existing_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("config.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|config| config.add_server("https://ci.example/", "CI"))
        .unwrap();
    let before = store.config().clone();
    let bytes = fs::read(&path).unwrap();
    assert_eq!(
        store.update(|config| config.add_server("https://ci.example/", "Duplicate")),
        Err(ConfigError::DuplicateServer)
    );
    let outcome: Result<(), ConfigError> = store.update(|config| {
        config.add_server("https://another.example/", "Another")?;
        Err(ConfigError::InvalidSelection)
    });
    assert_eq!(outcome, Err(ConfigError::InvalidSelection));
    assert_eq!(store.config(), &before);
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[test]
fn filesystem_failures_leave_memory_unchanged_and_report_redacted_errors() {
    let temp = tempfile::tempdir().unwrap();
    assert!(matches!(
        ConfigStore::open(temp.path()),
        Err(ConfigError::Storage)
    ));
    let parent = temp.path().join("blocked");
    let path = parent.join("config.json");
    let mut store = ConfigStore::open(&path).unwrap();
    fs::write(&parent, b"parent is a file").unwrap();
    assert_eq!(store.update(|_| Ok(())), Err(ConfigError::Storage));
    assert_eq!(
        store.update(|config| config.add_server("https://ci.example/", "CI")),
        Err(ConfigError::Storage)
    );
    assert!(store.config().servers().is_empty());
    fs::remove_file(&parent).unwrap();
    fs::create_dir_all(&path).unwrap();
    let marker = path.join("do-not-remove");
    fs::write(&marker, b"existing data").unwrap();
    assert_eq!(
        store.update(|config| config.add_server("https://ci.example/", "CI")),
        Err(ConfigError::Storage)
    );
    assert!(store.config().servers().is_empty());
    assert_eq!(fs::read(&marker).unwrap(), b"existing data");
}

#[test]
fn invalid_documents_are_rejected_without_touching_their_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("config.json");
    let base = json!({"url":"https://ci.example/","display_name":"CI","selected":[]});
    let mut bad_endpoint = base.clone();
    bad_endpoint["url"] = json!("https://user:secret@ci.example/");
    let mut bad_relative = base.clone();
    bad_relative["url"] = json!("https://ci.example/jenkins/");
    bad_relative["selected"] = json!([{"relative_url":"../outside/","path":["a"]}]);
    let mut bad_names = base.clone();
    bad_names["selected"] = json!([{"relative_url":"job/a/","path":[]}]);
    let mut secret = base.clone();
    secret["token"] = json!("secret-token");
    let mut absolute = base.clone();
    absolute["selected"] = json!([{"relative_url":"https://other.example/job/a/","path":["a"]}]);
    let mut leading_slash = base.clone();
    leading_slash["selected"] = json!([{"relative_url":"/job/a/","path":["a"]}]);
    for (document, expected) in [
        ("not json".into(), ConfigError::InvalidDocument),
        (
            json!({"version":99,"servers":[]}).to_string(),
            ConfigError::UnsupportedVersion,
        ),
        (
            json!({"version":1,"servers":[],"password":"secret"}).to_string(),
            ConfigError::InvalidDocument,
        ),
        (
            json!({"version":1,"servers":[bad_endpoint]}).to_string(),
            ConfigError::InvalidUrl,
        ),
        (
            json!({"version":1,"servers":[base.clone(),base.clone()]}).to_string(),
            ConfigError::DuplicateServer,
        ),
        (
            json!({"version":1,"servers":[bad_relative]}).to_string(),
            ConfigError::InvalidUrl,
        ),
        (
            json!({"version":1,"servers":[bad_names]}).to_string(),
            ConfigError::InvalidSelection,
        ),
        (
            json!({"version":1,"servers":[secret]}).to_string(),
            ConfigError::InvalidDocument,
        ),
        (
            json!({"version":1,"servers":[absolute]}).to_string(),
            ConfigError::InvalidSelection,
        ),
        (
            json!({"version":1,"servers":[leading_slash]}).to_string(),
            ConfigError::InvalidSelection,
        ),
    ] {
        fs::write(&path, &document).unwrap();
        assert_eq!(ConfigStore::open(&path).err(), Some(expected), "{document}");
        assert_eq!(fs::read_to_string(&path).unwrap(), document);
    }
}

#[test]
fn readers_observe_complete_documents_during_repeated_atomic_replacement() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("config.json");
    let mut store = ConfigStore::open(&path).unwrap();
    let base = store
        .update(|config| config.add_server("https://ci.example/", "Initial"))
        .unwrap();
    let started = Arc::new(Barrier::new(2));
    let done = Arc::new(AtomicBool::new(false));
    let (reader_path, reader_started, reader_done) = (path.clone(), started.clone(), done.clone());
    let reader = thread::spawn(move || {
        reader_started.wait();
        loop {
            assert_eq!(
                ConfigStore::open(&reader_path)
                    .unwrap()
                    .config()
                    .servers()
                    .len(),
                1
            );
            if reader_done.load(Ordering::Acquire) {
                break;
            }
        }
    });
    started.wait();
    for index in 0..20 {
        store
            .update(|config| config.edit_server(&base, &base, &format!("Label {index}")))
            .unwrap();
    }
    done.store(true, Ordering::Release);
    reader.join().unwrap();
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().servers()[&base].display_name,
        "Label 19"
    );
}

#[test]
fn relative_filenames_and_empty_configuration_round_trip() {
    let (file, cleanup) = tempfile::NamedTempFile::new_in(".").unwrap().into_parts();
    drop(file);
    let relative = std::path::Path::new(cleanup.file_name().unwrap());
    fs::remove_file(relative).unwrap();
    let mut store = ConfigStore::open(relative).unwrap();
    store.update(|_| Ok(())).unwrap();
    assert_eq!(
        ConfigStore::open(relative).unwrap().config(),
        &Configuration::default()
    );
    // cleanup owns this path and removes the replaced file when dropped.
}

#[test]
fn the_same_update_operation_handles_success_rejection_and_storage_failure() {
    fn add_controller(config: &mut Configuration) -> Result<String, ConfigError> {
        config.add_server("https://ci.example/", "CI")
    }
    let operation: fn(&mut Configuration) -> Result<String, ConfigError> = add_controller;
    let temp = tempfile::tempdir().unwrap();
    let mut store = ConfigStore::open(temp.path().join("config.json")).unwrap();
    assert_eq!(store.update(operation).unwrap(), "https://ci.example/");
    assert_eq!(store.update(operation), Err(ConfigError::DuplicateServer));
    let blocked = temp.path().join("blocked");
    let mut other = ConfigStore::open(blocked.join("config.json")).unwrap();
    fs::write(blocked, b"not a directory").unwrap();
    assert_eq!(other.update(operation), Err(ConfigError::Storage));
    assert!(other.config().servers().is_empty());
}

#[test]
fn paths_without_a_destination_filename_are_rejected_at_open() {
    for path in ["", ".", ".."] {
        assert_eq!(ConfigStore::open(path).err(), Some(ConfigError::Storage));
    }
}

#[test]
fn saved_project_acknowledgement_follows_selection_and_atomic_lifecycle() {
    use rusty_jenkins_tray::polling::JobKey;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    let base = "https://ci.example/";
    let other = "https://other.example/";
    let key = JobKey {
        controller: base.into(),
        relative_url: "job/api/".into(),
    };
    let second = JobKey {
        controller: other.into(),
        ..key.clone()
    };
    let job = job(base, "job/api/", &["API"]);
    store
        .update(|c| {
            c.add_server(base, "CI")?;
            c.add_server(other, "Other")?;
            c.set_selected(base, std::slice::from_ref(&job), true)?;
            c.set_selected(other, &[crate::job(other, "job/api/", &["API"])], true)?;
            c.set_project_acknowledged(&key, true)
        })
        .unwrap();
    assert!(
        ConfigStore::open(&path)
            .unwrap()
            .config()
            .is_project_acknowledged(&key)
    );
    assert!(!store.config().is_project_acknowledged(&second));
    let before = store.config().clone();
    let bytes = fs::read(&path).unwrap();
    let invalid = JobKey {
        relative_url: "job/missing/".into(),
        ..key.clone()
    };
    assert_eq!(
        store.update(|c| c.set_project_acknowledged(&invalid, true)),
        Err(ConfigError::InvalidSelection)
    );
    let unknown = JobKey {
        controller: "https://missing.example/".into(),
        ..key.clone()
    };
    assert_eq!(
        store.update(|c| c.set_project_acknowledged(&unknown, true)),
        Err(ConfigError::UnknownServer)
    );
    assert!(!store.config().is_project_acknowledged(&unknown));
    assert_eq!(store.config(), &before);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let mut c = before.clone();
    assert!(
        c.set_selected(
            base,
            &[job.clone(), crate::job(other, "job/wrong/", &["Wrong"])],
            false
        )
        .is_err()
    );
    assert_eq!(c, before);
    c.set_selected(base, &[crate::job(base, "job/api/", &["Renamed"])], true)
        .unwrap();
    assert!(c.is_project_acknowledged(&key));
    let moved = c
        .edit_server(base, "https://moved.example/context/", "Moved")
        .unwrap();
    let moved_key = JobKey {
        controller: moved.clone(),
        ..key.clone()
    };
    assert!(c.is_project_acknowledged(&moved_key));
    c.edit_server(&moved, &moved, "Label").unwrap();
    assert!(c.is_project_acknowledged(&moved_key));
    c.set_selected(&moved, &[crate::job(&moved, "job/api/", &["API"])], false)
        .unwrap();
    c.set_selected(&moved, &[crate::job(&moved, "job/api/", &["API"])], true)
        .unwrap();
    assert!(!c.is_project_acknowledged(&moved_key));
    c.set_project_acknowledged(&moved_key, true).unwrap();
    c.clear_selected(&moved).unwrap();
    assert!(c.project_acknowledgements().is_empty());
    c.set_project_acknowledged(&second, true).unwrap();
    c.remove_server(other).unwrap();
    assert!(c.project_acknowledgements().is_empty());
    store
        .update(|c| c.set_project_acknowledged(&key, false))
        .unwrap();
    assert!(
        !ConfigStore::open(&path)
            .unwrap()
            .config()
            .is_project_acknowledged(&key)
    );
}

#[test]
fn monitor_layout_round_trips_legacy_and_current_settings_per_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let other_path = directory.path().join("other.json");
    let old = br#"{"version":1,"servers":[]}"#;
    fs::write(&path, old).unwrap();
    let mut store = ConfigStore::open(&path).unwrap();
    assert_eq!(store.config().monitor_layout(), MonitorLayout::Detailed);
    assert_eq!(fs::read(&path).unwrap(), old);

    store.update(|_| Ok(())).unwrap();
    let mut version_two: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(version_two["version"], 2);
    assert!(version_two.get("monitor_layout").is_none());
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().monitor_layout(),
        MonitorLayout::Detailed
    );

    version_two["compact_monitor"] = json!(true);
    let compact = serde_json::to_vec(&version_two).unwrap();
    fs::write(&path, &compact).unwrap();
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().monitor_layout(),
        MonitorLayout::Compact
    );
    assert_eq!(fs::read(&path).unwrap(), compact);
    version_two["monitor_layout"] = json!("detailed");
    fs::write(&other_path, serde_json::to_vec(&version_two).unwrap()).unwrap();
    assert_eq!(
        ConfigStore::open(&other_path)
            .unwrap()
            .config()
            .monitor_layout(),
        MonitorLayout::Detailed
    );

    ConfigStore::open(&path)
        .unwrap()
        .update(|config| {
            config.set_monitor_layout(MonitorLayout::Table);
            config.merge_import(&Configuration::default(), true)
        })
        .unwrap();
    assert_eq!(
        ConfigStore::open(&path).unwrap().config().monitor_layout(),
        MonitorLayout::Table
    );
    assert_eq!(
        ConfigStore::open(&other_path)
            .unwrap()
            .config()
            .monitor_layout(),
        MonitorLayout::Detailed
    );
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved["monitor_layout"], "table");
    assert!(saved.get("compact_monitor").is_none());

    version_two["compact_monitor"] = json!("true");
    let malformed = serde_json::to_vec(&version_two).unwrap();
    fs::write(&path, &malformed).unwrap();
    assert!(matches!(
        ConfigStore::open(&path),
        Err(ConfigError::InvalidDocument)
    ));
    assert_eq!(fs::read(&path).unwrap(), malformed);
}

#[test]
fn acknowledgement_schema_defaults_validates_and_preserves_bytes_on_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let key = rusty_jenkins_tray::polling::JobKey {
        controller: "https://ci.example/".into(),
        relative_url: "job/api/".into(),
    };
    let mut document = json!({"version":1,"servers":[{"url":key.controller,"display_name":"CI","selected":[{"relative_url":"job/api/","path":["API"]}]}]});
    fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
    let mut store = ConfigStore::open(&path).unwrap();
    assert!(!store.config().is_project_acknowledged(&key));
    store
        .update(|c| c.set_project_acknowledged(&key, true))
        .unwrap();
    document = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(document["servers"][0]["selected"][0]["acknowledged"], true);
    document["servers"][0]["selected"][0]
        .as_object_mut()
        .unwrap()
        .remove("acknowledged");
    fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
    assert!(
        !ConfigStore::open(&path)
            .unwrap()
            .config()
            .is_project_acknowledged(&key)
    );
    for bad in [json!("true"), json!(null), json!(1)] {
        document["servers"][0]["selected"][0]["acknowledged"] = bad;
        let bytes = serde_json::to_vec(&document).unwrap();
        fs::write(&path, &bytes).unwrap();
        assert!(matches!(
            ConfigStore::open(&path),
            Err(ConfigError::InvalidDocument)
        ));
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn acknowledgement_rejects_a_noncanonical_identity_without_losing_saved_policy() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let bytes = serde_json::to_vec(&json!({"version":1,"servers":[{"url":"https://ci.example/","display_name":"CI","selected":[{"relative_url":"job/unused/../api/","path":["API"],"acknowledged":true}]}]})).unwrap();
    fs::write(&path, &bytes).unwrap();
    assert!(matches!(
        ConfigStore::open(&path),
        Err(ConfigError::InvalidSelection)
    ));
    assert_eq!(fs::read(&path).unwrap(), bytes);
}
