use rusty_jenkins_tray::{
    config::Configuration,
    legacy_import::{ImportError, ImportNotice, decode},
    polling::JobKey,
};
use serde_json::{Value, json};

fn fixture() -> Value {
    json!({
        "servers": [{
            "url": "https://ci.example/jenkins", "displayName": "Production",
            "credentials": ["migration-user", "bWlncmF0aW9uLXNlY3JldA=="],
            "ignoreUntrustedCertificate": true,
            "projects": [{"name":"feature/foo", "displayName":"Friendly",
                "url":"https://ci.example/jenkins/job/team/job/feature%2Ffoo/",
                "acknowledged":true, "token":"build-secret", "causetext":"requested"}]
        }, {"url":"http://other.example/", "displayName":null}],
        "generalSettings": {"refreshIntervalInSeconds":31, "checkForUpdates":false,
            "updateMainWindowIcon":true, "showProjectDisplayNameInMainUI":true,
            "integrateWithClaimPlugin":true},
        "notificationSettings": {"soundNotifications":true, "balloonNotifications":true,
            "failedSoundPath":"C:\\private\\sound.wav", "treatUnstableAsFailed":true}
    })
}
fn parse(value: &Value) -> Result<rusty_jenkins_tray::legacy_import::ImportCandidate, ImportError> {
    decode(&serde_json::to_vec(value).unwrap())
}

#[test]
fn classification_requires_opt_in_and_preserves_local_event_filters() {
    use rusty_jenkins_tray::notifications::{NotificationKind, NotificationSettings};
    use std::collections::BTreeSet;

    let source = parse(&json!({
        "servers": [],
        "notificationSettings": {"treatUnstableAsFailed": true}
    }))
    .unwrap()
    .configuration;
    for replace in [false, true] {
        let mut current = Configuration::default();
        let local = NotificationSettings {
            enabled: false,
            muted: BTreeSet::from([NotificationKind::Aborted]),
            ..Default::default()
        };
        current.set_notifications(local.clone());
        current.merge_import(&source, replace).unwrap();
        assert_eq!(
            current.notifications(),
            &NotificationSettings {
                treat_unstable_as_failed: replace,
                ..local
            }
        );
    }
}

#[test]
fn original_settings_secrets_and_compatibility_notices_are_preserved_separately() {
    let candidate = parse(&fixture()).unwrap();
    let controller = "https://ci.example/jenkins/";
    let relative = "job/team/job/feature%2Ffoo/";
    assert_eq!(candidate.configuration.servers().len(), 2);
    let server = &candidate.configuration.servers()[controller];
    assert_eq!(server.display_name, "Production");
    assert_eq!(server.selected[relative], ["feature/foo"]);
    assert_eq!(
        candidate.configuration.servers()["http://other.example/"].display_name,
        "http://other.example/"
    );
    assert_eq!(candidate.configuration.refresh_interval_seconds(), 31);
    assert!(!candidate.configuration.automatic_update_checks());
    assert!(candidate.configuration.delivery().enabled);
    assert!(candidate.configuration.delivery().sound);
    assert!(
        candidate
            .configuration
            .notifications()
            .treat_unstable_as_failed
    );
    assert_eq!(
        candidate.credentials[controller].username(),
        "migration-user"
    );
    assert_eq!(
        candidate.credentials[controller].token(),
        "migration-secret"
    );
    let options = &candidate.build_options[&JobKey {
        controller: controller.into(),
        relative_url: relative.into(),
    }];
    assert_eq!(options.token(), "build-secret");
    assert_eq!(options.cause(), "requested");
    assert_eq!(candidate.notices.len(), 2);
    assert!(candidate.configuration.show_project_display_names());
    assert!(
        candidate
            .notices
            .contains(&ImportNotice::CertificateValidationRequired(
                controller.into()
            ))
    );
    assert_eq!(
        candidate.configuration.custom_sounds()[&rusty_jenkins_tray::alerts::SoundKind::Failed],
        r"C:\private\sound.wav"
    );
    assert!(candidate.notices.contains(&ImportNotice::Acknowledgements));
    let diagnostic = format!("{candidate:?}");
    for private in [
        "Production",
        "ci.example",
        "migration-user",
        "migration-secret",
        "build-secret",
        "requested",
        "sound.wav",
    ] {
        assert!(!diagnostic.contains(private), "Debug exposed input");
    }
}

#[test]
fn missing_preferences_bom_and_null_optional_fields_follow_original_defaults() {
    let source = json!({"servers":[{"url":"https://ci.example", "displayName":"", "credentials":null,
        "projects":[{"name":"one", "url":"https://ci.example/job/one", "token":null,"causetext":null,"displayName":null}]}]});
    let mut bytes = vec![0xef, 0xbb, 0xbf];
    bytes.extend(serde_json::to_vec(&source).unwrap());
    let candidate = decode(&bytes).unwrap();
    assert_eq!(candidate.configuration.refresh_interval_seconds(), 15);
    assert!(candidate.configuration.automatic_update_checks());
    assert!(!candidate.configuration.delivery().enabled);
    assert!(!candidate.configuration.delivery().sound);
    assert!(candidate.credentials.is_empty());
    assert!(candidate.build_options.is_empty());
    assert!(candidate.notices.is_empty());
    assert_eq!(
        candidate.configuration.servers()["https://ci.example/"].selected["job/one/"],
        ["one"]
    );
    assert!(
        parse(&json!({"servers":[]}))
            .unwrap()
            .configuration
            .servers()
            .is_empty()
    );
}

#[test]
fn malformed_unknown_duplicate_and_invalid_settings_fail_without_partial_candidates() {
    for bytes in [
        b"{".as_slice(), b"null", b"{}", b"{\"servers\":[],\"servers\":[]}",
        b"{\"version\":2,\"servers\":[]}",
        b"{\"servers\":[],\"generalSettings\":{\"checkForUpdates\":true,\"checkForUpdates\":false}}",
        b"{\"servers\":[],\"notificationSettings\":{\"unknown\":\"private\"}}",
        b"{\"servers\":[],\"generalSettings\":null}",
    ] {
        assert_eq!(decode(bytes).unwrap_err(), ImportError::InvalidDocument);
    }
    for pointer in [
        "/servers/0/url",
        "/servers/0/projects/0/name",
        "/generalSettings/checkForUpdates",
        "/servers/0/ignoreUntrustedCertificate",
        "/notificationSettings/soundNotifications",
    ] {
        let mut source = fixture();
        *source.pointer_mut(pointer).unwrap() = json!(42);
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidDocument);
    }
    for field in [
        "/generalSettings/refreshIntervalInSeconds",
        "/notificationSettings/treatUnstableAsFailed",
    ] {
        let mut source = fixture();
        *source.pointer_mut(field).unwrap() = Value::Null;
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidDocument);
    }
    for seconds in [0, 1_000_001] {
        let mut source = fixture();
        source["generalSettings"]["refreshIntervalInSeconds"] = json!(seconds);
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidSettings);
    }
    for value in [json!(-1), json!(1.5), json!("overflow")] {
        let mut source = fixture();
        source["generalSettings"]["refreshIntervalInSeconds"] = value;
        assert!(parse(&source).is_err());
    }
    for (pointer, unknown) in [
        ("/servers/0", "password"),
        ("/servers/0/projects/0", "futureOption"),
        ("/generalSettings", "futureOption"),
    ] {
        let mut source = fixture();
        source.pointer_mut(pointer).unwrap()[unknown] = json!("private");
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidDocument);
    }
    for name in ["", "   ", "bad\nname"] {
        let mut source = fixture();
        source["servers"][0]["projects"][0]["name"] = json!(name);
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidSettings);
    }
    for url in [
        "https://elsewhere.example/job/x/",
        "https://ci.example/other/job/x/",
        "https://ci.example/jenkins/",
        "https://ci.example/jenkins/job/../x/",
        "https://ci.example/jenkins/job/%2e%2e/x/",
        "https://ci.example/jenkins/job/x/?secret=value",
        "https://ci.example/jenkins/job/x/#secret",
        "https://user:secret@ci.example/jenkins/job/x/",
        "https://ci.example/jenkins/job\\x/",
        " https://ci.example/jenkins/job/x/",
        "https://ci.example/jenkins/job/\nx/",
        "file:///job/x/",
    ] {
        let mut source = fixture();
        source["servers"][0]["projects"][0]["url"] = json!(url);
        assert_eq!(
            parse(&source).unwrap_err(),
            ImportError::InvalidSettings,
            "{url}"
        );
    }
    for url in [
        "file:///private",
        "https://user:secret@ci.example",
        "bad",
        "https://ci.example/../jenkins/",
    ] {
        let mut source = fixture();
        source["servers"][0]["url"] = json!(url);
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidSettings);
    }
    let mut source = fixture();
    let copy = source["servers"][0].clone();
    source["servers"].as_array_mut().unwrap().push(copy);
    assert_eq!(parse(&source).unwrap_err(), ImportError::DuplicateIdentity);
    let mut source = fixture();
    let mut copy = source["servers"][0]["projects"][0].clone();
    copy["url"] = json!("https://ci.example/jenkins/job/team/job/feature%2Ffoo");
    source["servers"][0]["projects"]
        .as_array_mut()
        .unwrap()
        .push(copy);
    assert_eq!(parse(&source).unwrap_err(), ImportError::DuplicateIdentity);
}

#[test]
fn malformed_credentials_and_options_never_fall_back_to_anonymous() {
    for credentials in [
        json!(["user", "not base64!"]),
        json!(["user", "/w=="]),
        json!(["user", ""]),
        json!(["", "c2VjcmV0"]),
        json!(["bad:user", "c2VjcmV0"]),
        json!(["user", "c2VjcmV0Cg=="]),
    ] {
        let mut source = fixture();
        source["servers"][0]["credentials"] = credentials;
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidCredentials);
    }
    for credentials in [
        json!(["user"]),
        json!(["user", "secret", "extra"]),
        json!({"password":"secret"}),
        json!([null, null]),
    ] {
        let mut source = fixture();
        source["servers"][0]["credentials"] = credentials;
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidDocument);
    }
    for (field, value) in [
        ("token", "\nsecret".to_owned()),
        ("causetext", " ".into()),
        ("token", "x".repeat(1025)),
    ] {
        let mut source = fixture();
        source["servers"][0]["projects"][0][field] = json!(value);
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidCredentials);
    }
    // Cause-only options are supported by the existing protected options API.
    let mut source = fixture();
    source["servers"][0]["projects"][0]["token"] = json!("");
    assert_eq!(
        parse(&source)
            .unwrap()
            .build_options
            .values()
            .next()
            .unwrap()
            .cause(),
        "requested"
    );
    // Token-only is likewise retained, without inventing a cause.
    source["servers"][0]["projects"][0]["token"] = json!("secret");
    source["servers"][0]["projects"][0]["causetext"] = Value::Null;
    assert_eq!(
        parse(&source)
            .unwrap()
            .build_options
            .values()
            .next()
            .unwrap()
            .cause(),
        ""
    );
}

#[test]
fn input_and_collection_limits_reject_overflow_and_accept_the_exact_boundaries() {
    use rusty_jenkins_tray::legacy_import::{MAX_BYTES, MAX_PROJECTS, MAX_SERVERS};
    let mut bytes = serde_json::to_vec(&json!({"servers":[]})).unwrap();
    bytes.resize(MAX_BYTES, b' ');
    assert!(decode(&bytes).is_ok());
    bytes.push(b' ');
    assert_eq!(decode(&bytes).unwrap_err(), ImportError::TooLarge);
    let servers: Vec<Value> = (0..MAX_SERVERS)
        .map(|i| json!({"url":format!("https://ci{i}.example/")}))
        .collect();
    let mut source = json!({"servers":servers});
    assert_eq!(
        parse(&source).unwrap().configuration.servers().len(),
        MAX_SERVERS
    );
    source["servers"]
        .as_array_mut()
        .unwrap()
        .push(json!({"url":"https://extra.example/"}));
    assert_eq!(parse(&source).unwrap_err(), ImportError::TooLarge);
    let projects: Vec<Value> = (0..MAX_PROJECTS)
        .map(|i| json!({"name":format!("{i}"),"url":format!("https://ci.example/job/{i}/")}))
        .collect();
    let mut source = json!({"servers":[{"url":"https://ci.example", "projects":projects}]});
    assert_eq!(
        parse(&source).unwrap().configuration.servers()["https://ci.example/"]
            .selected
            .len(),
        MAX_PROJECTS
    );
    source["servers"].as_array_mut().unwrap().push(json!({"url":"https://other.example/", "projects":[{"name":"x","url":"https://other.example/job/x/"}]}));
    assert_eq!(parse(&source).unwrap_err(), ImportError::TooLarge);
}

#[test]
fn import_rejects_repaired_endpoints_and_relative_references_that_cannot_restart() {
    for url in [
        "https:ci.example",
        "https:/ci.example",
        "https://ci.example/jenkins//job/x/",
    ] {
        let source = if url.contains("//job/") {
            json!({"servers":[{"url":"https://ci.example/jenkins/", "projects":[{"name":"x","url":url}]}]})
        } else {
            json!({"servers":[{"url":url}]})
        };
        assert_eq!(parse(&source).unwrap_err(), ImportError::InvalidSettings);
    }
    let candidate = parse(&fixture()).unwrap();
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let mut store = rusty_jenkins_tray::config::ConfigStore::open(&path).unwrap();
    store
        .update(|config| {
            *config = candidate.configuration.clone();
            Ok(())
        })
        .unwrap();
    let saved = std::fs::read_to_string(&path).unwrap();
    for secret in [
        "migration-user",
        "migration-secret",
        "build-secret",
        "requested",
    ] {
        assert!(!saved.contains(secret));
    }
    assert_eq!(
        rusty_jenkins_tray::config::ConfigStore::open(&path)
            .unwrap()
            .config(),
        &candidate.configuration
    );
}

#[test]
fn sound_only_legacy_delivery_has_an_explicit_compatibility_notice() {
    let candidate = parse(&json!({"servers":[],"notificationSettings":{"soundNotifications":true,"balloonNotifications":false}})).unwrap();
    assert!(candidate.configuration.delivery().sound);
    assert!(!candidate.configuration.delivery().enabled);
    assert_eq!(
        candidate.notices.len(),
        1,
        "legacy independent sounds need an explicit delivery compatibility notice"
    );
}
