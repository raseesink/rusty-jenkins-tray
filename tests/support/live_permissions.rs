//! Real scoped authorization and saved-job permission-change acceptance.
use super::*;
use rusty_jenkins_tray::{
    config::ConfigStore,
    jenkins::{DiscoveryError, TriggerError},
    notifications::NotificationState,
    polling::JobKey,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
enum Change {
    Revoke,
    Restore,
}
impl Change {
    fn name(self) -> &'static str {
        match self {
            Self::Revoke => "revoke",
            Self::Restore => "restore",
        }
    }
}
fn change_permissions(server: &Controller, change: Change) {
    let request = server.home.path().join("rjt-permission-request");
    let staged = server.home.path().join("rjt-permission-request.part");
    let ack = server.home.path().join("rjt-permission-ack");
    assert!(
        !request.exists(),
        "previous permission control is still pending"
    );
    if ack.exists() {
        fs::remove_file(&ack).unwrap();
    }
    fs::write(&staged, change.name()).unwrap();
    fs::rename(&staged, &request).unwrap();
    observe("permission control acknowledgement", || {
        assert!(
            !server
                .home
                .path()
                .join("rjt-permission-control-failed")
                .exists(),
            "owned permission control failed"
        );
        fs::read_to_string(&ack)
            .ok()
            .filter(|value| value == change.name())
    });
}
fn names(client: &JenkinsClient) -> BTreeSet<String> {
    client
        .discover(18)
        .expect("scoped real discovery")
        .into_iter()
        .map(|job| job.path.join("/"))
        .collect()
}
fn next_build(server: &Controller) -> u64 {
    let response = server
        .raw
        .get(format!(
            "{}api/json?tree=nextBuildNumber",
            server.job("success")
        ))
        .basic_auth("rjt-fixture", Some(server.token().as_str()))
        .send()
        .unwrap();
    response_json(response)["nextBuildNumber"].as_u64().unwrap()
}

fn scoped_queue_acceptance(
    server: &Controller,
    admin: &JenkinsClient,
    reader: &JenkinsClient,
    hidden: &JenkinsClient,
) {
    let job = server.job("queued");
    admin.trigger_build(&job).expect("owned blocked submission");
    let id = observe("scoped observed queue identity", || {
        reader
            .snapshot(&job)
            .unwrap()
            .queue_item
            .and_then(|item| item.id)
    });
    assert!(id > 0 && id <= i64::MAX as u64);
    for (client, expected_status) in [(reader, 422), (hidden, 404)] {
        assert_eq!(
            client.cancel_queue_item(id),
            Err(TriggerError::Http(expected_status))
        );
        let retained = admin.snapshot(&job).unwrap();
        assert_eq!(retained.queue_item.and_then(|item| item.id), Some(id));
        assert!(retained.last_build.is_none());
    }
    println!(
        "PASS scoped queue 422/hidden 404 denial retains exact observed ID and no completed build"
    );
    admin
        .cancel_queue_item(id)
        .expect("authorized observed-ID cancellation");
    observe("scoped queue removal", || {
        let snapshot = admin.snapshot(&job).unwrap();
        assert!(snapshot.last_build.is_none());
        snapshot.queue_item.is_none().then_some(())
    });
    assert_eq!(admin.cancel_queue_item(id), Err(TriggerError::Http(500)));
    assert!(reader.snapshot(&job).unwrap().queue_item.is_none());
    println!(
        "PASS authorized scoped queue removal and cached retired-ID 500 without invented build"
    );

    // A deliberate new submission must not be substituted for the retired ID.
    admin
        .trigger_build(&job)
        .expect("owned replacement submission");
    let replacement = observe("scoped replacement queue identity", || {
        reader
            .snapshot(&job)
            .unwrap()
            .queue_item
            .and_then(|item| item.id)
    });
    assert_ne!(replacement, id);
    assert_eq!(admin.cancel_queue_item(id), Err(TriggerError::Http(500)));
    let retained = admin.snapshot(&job).unwrap();
    assert_eq!(
        retained.queue_item.and_then(|item| item.id),
        Some(replacement)
    );
    assert!(retained.last_build.is_none());
    admin
        .cancel_queue_item(replacement)
        .expect("authorized replacement cleanup");
    observe("replacement queue removal", || {
        let snapshot = reader.snapshot(&job).unwrap();
        assert!(snapshot.last_build.is_none());
        snapshot.queue_item.is_none().then_some(())
    });
    println!("PASS retired-ID failure preserves independently observed replacement queue item");
}

pub fn permission_acceptance(runtime: Runtime, plugins: PluginSet) {
    let server = Controller::start(runtime, Some(&plugins));
    let reader_token =
        Zeroizing::new(fs::read_to_string(server.home.path().join("rjt-reader-token")).unwrap());
    let builder_token =
        Zeroizing::new(fs::read_to_string(server.home.path().join("rjt-builder-token")).unwrap());
    assert!(!reader_token.is_empty() && !builder_token.is_empty() && reader_token != builder_token);
    // Allow the same time as desktop cancellation for Jenkins to render a
    // retired item's error page on a cold controller.
    let admin = JenkinsClient::with_transport(
        &server.base,
        Some(("rjt-fixture".into(), server.token().to_string())),
        Duration::from_secs(10),
        TransportOptions {
            proxy: ProxyRouting::Direct,
            ..Default::default()
        },
    )
    .unwrap();
    let reader = server.client(Some(("rjt-reader".into(), reader_token.to_string())));
    let builder = server.client(Some(("rjt-builder".into(), builder_token.to_string())));
    let anonymous = server.client(None);
    assert_eq!(
        anonymous.discover(18),
        Err(DiscoveryError::Read(ReadError::Http(403)))
    );
    assert_eq!(
        names(&admin),
        [
            "rjt-success",
            "rjt-failure",
            "rjt-running",
            "rjt-queued",
            "rjt-plugin-root/left/same",
            "rjt-plugin-root/right/same",
            "rjt-plugin-root/org/repo/main",
            "rjt-plugin-root/org/repo/feature%2Fone",
            "rjt-plugin-root/org/repo/literal%252Fone",
            "rjt-plugin-root/org/repo/rélease + 1",
        ]
        .map(String::from)
        .into()
    );
    assert_eq!(
        names(&reader),
        ["rjt-success", "rjt-queued"].map(String::from).into()
    );
    assert_eq!(names(&builder), ["rjt-success".to_owned()].into());
    assert!(admin.snapshot(&server.job("failure")).is_ok());
    assert_eq!(
        reader.snapshot(&server.job("failure")),
        Err(ReadError::Http(404))
    );
    println!(
        "PASS real scoped admin/reader/builder inventories, anonymous denial and hidden direct read"
    );

    assert_eq!(next_build(&server), 1);
    assert_eq!(
        reader.trigger_build(&server.job("success")),
        Err(TriggerError::Http(403))
    );
    assert_eq!(next_build(&server), 1);
    assert!(
        admin
            .snapshot(&server.job("success"))
            .unwrap()
            .queue_item
            .is_none()
    );
    assert!(
        admin
            .snapshot(&server.job("success"))
            .unwrap()
            .last_build
            .is_none()
    );
    builder
        .trigger_build(&server.job("success"))
        .expect("authorized scoped builder submission");
    completed(&reader, &server.job("success"), 1, "SUCCESS");
    assert_eq!(next_build(&server), 2);
    println!(
        "PASS denied read-only write without side effect and one observed scoped-builder completion"
    );

    let selected = reader
        .discover(18)
        .unwrap()
        .into_iter()
        .filter(|job| job.job.name == "rjt-success")
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    let settings_path = server.home.path().join("rjt-scoped-settings.json");
    let mut store = ConfigStore::open(&settings_path).unwrap();
    let key = JobKey {
        controller: server.base.clone(),
        relative_url: "job/rjt-success/".into(),
    };
    store
        .update(|config| {
            config.add_server(&server.base, "Owned scoped fixture")?;
            config.set_selected(&server.base, &selected, true)?;
            config.set_project_acknowledged(&key, true)
        })
        .unwrap();
    let saved = fs::read(&settings_path).unwrap();
    let config = ConfigStore::open(&settings_path).unwrap().config().clone();
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    vault
        .save(
            &server.base,
            &Credentials::new("rjt-reader", &reader_token).unwrap(),
        )
        .unwrap();
    let mut source = RecordingSource {
        inner: JenkinsSource::new(vault, Duration::from_secs(4)),
        reads: Vec::new(),
    };
    let mut poller = Poller::default();
    let baseline = poller.refresh(&config, &mut source, &PollControl::default(), &|| {
        Duration::ZERO
    });
    let previous = baseline.jobs.get(&key).unwrap().clone();
    assert!(previous.error.is_none());
    assert_eq!(
        previous
            .snapshot
            .as_ref()
            .unwrap()
            .last_build
            .as_ref()
            .unwrap()
            .number,
        1
    );
    let mut policy = NotificationState::default();
    policy.restore_project_acknowledgements(config.project_acknowledgements());
    assert!(policy.observe(&baseline, config.notifications()).is_empty());
    assert_eq!(policy.tray().result, BuildResult::Successful);

    change_permissions(&server, Change::Revoke);
    assert_eq!(
        reader.snapshot(&server.job("success")),
        Err(ReadError::Http(403))
    );
    assert_eq!(names(&reader), ["rjt-queued".to_owned()].into());
    assert!(admin.snapshot(&server.job("success")).is_ok());
    assert!(builder.snapshot(&server.job("success")).is_ok());
    source.reads.clear();
    let stale = poller.refresh(&config, &mut source, &PollControl::default(), &|| {
        Duration::from_secs(1)
    });
    let view = stale
        .jobs
        .get(&key)
        .expect("selected key must remain after permission loss");
    assert_eq!(view.error, Some(PollError::Read(ReadError::Http(403))));
    assert_eq!(view.snapshot, previous.snapshot);
    assert_eq!(view.last_success, previous.last_success);
    assert!(policy.observe(&stale, config.notifications()).is_empty());
    assert_eq!(policy.tray().result, BuildResult::Indeterminate);
    assert_eq!(source.reads, vec![server.job("success")]);
    assert_eq!(fs::read(&settings_path).unwrap(), saved);
    assert_eq!(ConfigStore::open(&settings_path).unwrap().config(), &config);
    println!(
        "PASS real permission revocation retains saved selection/raw snapshot/time and exposes acknowledged tray uncertainty"
    );

    change_permissions(&server, Change::Restore);
    source.reads.clear();
    let recovered = poller.refresh(&config, &mut source, &PollControl::default(), &|| {
        Duration::from_secs(2)
    });
    let view = recovered.jobs.get(&key).unwrap();
    assert!(view.error.is_none());
    assert_eq!(
        view.snapshot
            .as_ref()
            .unwrap()
            .last_build
            .as_ref()
            .unwrap()
            .number,
        1
    );
    assert_eq!(view.last_success, Some(Duration::from_secs(2)));
    assert!(
        policy
            .observe(&recovered, config.notifications())
            .is_empty()
    );
    assert_eq!(policy.tray().result, BuildResult::Successful);
    assert_eq!(source.reads, vec![server.job("success")]);
    assert_eq!(fs::read(&settings_path).unwrap(), saved);
    assert_eq!(next_build(&server), 2);
    assert!(
        admin
            .snapshot(&server.job("success"))
            .unwrap()
            .queue_item
            .is_none()
    );
    assert_eq!(
        names(&reader),
        ["rjt-success", "rjt-queued"].map(String::from).into()
    );
    println!(
        "PASS restored access recovers same build without notifications, submission replay or settings rewrite"
    );

    let ack = server.home.path().join("rjt-permission-ack");
    fs::remove_file(&ack).unwrap();
    fs::write(
        server.home.path().join("rjt-permission-request"),
        "unexpected",
    )
    .unwrap();
    observe("invalid control rejection", || {
        server
            .home
            .path()
            .join("rjt-permission-control-failed")
            .exists()
            .then_some(())
    });
    assert!(!ack.exists());
    assert!(reader.snapshot(&server.job("success")).is_ok());
    assert_eq!(next_build(&server), 2);
    println!("PASS unsupported fixture control rejects without changing restored permissions");
    scoped_queue_acceptance(&server, &admin, &reader, &builder);
    let addr = server.addr;
    let home = server.home.path().to_owned();
    drop(server);
    assert!(!home.exists());
    assert!(TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_err());
    println!("PASS permission-profile owned controller/home/listener cleanup");
}
