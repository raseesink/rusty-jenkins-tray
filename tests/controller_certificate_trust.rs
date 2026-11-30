use rcgen::{BasicConstraints, CertificateParams, IsCa, KeyPair};
use rusty_jenkins_tray::config::{ConfigError, ConfigStore, Configuration, ControllerCertificate};
use sha2::{Digest, Sha256};
use std::fs;

#[allow(dead_code)]
#[path = "support/update_https.rs"]
mod tls;

fn certificate(is_ca: IsCa) -> rcgen::Certificate {
    let mut params = CertificateParams::new(vec!["localhost".into()]).unwrap();
    params.is_ca = is_ca;
    params.self_signed(&KeyPair::generate().unwrap()).unwrap()
}

#[test]
fn reviews_one_bounded_ca_and_fingerprints_its_der() {
    use base64::{Engine as _, engine::general_purpose::STANDARD};

    let ca = certificate(IsCa::Ca(BasicConstraints::Unconstrained));
    let pem = ca.pem();
    let reviewed = ControllerCertificate::from_pem(&pem.replace('\n', "\r\n")).unwrap();
    let fingerprint = Sha256::digest(ca.der().as_ref())
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(":");
    assert_eq!(reviewed.fingerprint(), fingerprint);
    assert_eq!(reviewed, ControllerCertificate::from_pem(&pem).unwrap());

    let with_extensions = |usages, extensions| {
        let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.key_usages = usages;
        params.custom_extensions = extensions;
        params
            .self_signed(&KeyPair::generate().unwrap())
            .unwrap()
            .pem()
    };
    let mut extra_der = ca.der().as_ref().to_vec();
    extra_der.push(0);
    for invalid in [
        String::new(),
        " ".repeat(32 * 1024 + 1) + &pem,
        pem.repeat(2),
        format!("{pem}unexpected"),
        pem.replace("CERTIFICATE", "PRIVATE KEY"),
        pem.replace(&pem.lines().nth(1).unwrap().to_owned(), "!invalid!"),
        "-----BEGIN CERTIFICATE-----\nAA==\n-----END CERTIFICATE-----".into(),
        certificate(IsCa::NoCa).pem(),
        format!(
            "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----",
            STANDARD.encode(extra_der)
        ),
        with_extensions(vec![rcgen::KeyUsagePurpose::DigitalSignature], vec![]),
        with_extensions(
            vec![],
            vec![rcgen::CustomExtension::from_oid_content(
                &[2, 5, 29, 15],
                vec![0],
            )],
        ),
        with_extensions(
            vec![],
            vec![rcgen::CustomExtension::from_oid_content(
                &[2, 5, 29, 19],
                vec![0x30, 0],
            )],
        ),
    ] {
        assert_eq!(
            ControllerCertificate::from_pem(&invalid),
            Err(ConfigError::InvalidCertificate)
        );
    }
}

#[test]
fn persists_by_normalized_address_and_drops_trust_on_move_or_removal() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    fs::write(
        &path,
        r#"{"version":1,"servers":[{"url":"https://ci.example/team","display_name":"CI","selected":[]}]}"#,
    )
    .unwrap();
    let mut store = ConfigStore::open(&path).unwrap();
    let address = "https://ci.example/team/";
    let other = "https://ci.example/other/";
    let http = "http://ci.example/team/";
    let ca = ControllerCertificate::from_pem(
        &certificate(IsCa::Ca(BasicConstraints::Unconstrained)).pem(),
    )
    .unwrap();
    assert_eq!(store.config().controller_certificate(address), None);
    store.update(|c| c.add_server(http, "HTTP")).unwrap();
    assert_eq!(
        store.update(|c| c.set_controller_certificate(http, Some(ca.clone()))),
        Err(ConfigError::InvalidCertificate)
    );
    assert_eq!(
        store.update(|c| c.set_controller_certificate(other, Some(ca.clone()))),
        Err(ConfigError::UnknownServer)
    );
    store
        .update(|c| c.set_controller_certificate("https://CI.example:443/team", Some(ca.clone())))
        .unwrap();
    store
        .update(|c| c.edit_server(address, address, "Renamed"))
        .unwrap();
    let mut store = ConfigStore::open(&path).unwrap();
    assert_eq!(store.config().controller_certificate(address), Some(&ca));
    assert_eq!(store.config().controller_certificate(other), None);
    let mut imported = Configuration::default();
    imported.merge_import(store.config(), false).unwrap();
    assert_eq!(imported.controller_certificate(address), None);
    assert!(imported.servers().contains_key(address));
    store
        .update(|c| c.edit_server(address, other, "Moved"))
        .unwrap();
    assert_eq!(store.config().controller_certificate(other), None);

    store
        .update(|c| c.set_controller_certificate(other, Some(ca.clone())))
        .unwrap();
    store
        .update(|c| c.set_controller_certificate(other, None))
        .unwrap();
    assert_eq!(
        ConfigStore::open(&path)
            .unwrap()
            .config()
            .controller_certificate(other),
        None
    );
    store
        .update(|c| c.set_controller_certificate(other, Some(ca)))
        .unwrap();
    store.update(|c| c.remove_server(other)).unwrap();
    store.update(|c| c.add_server(other, "Re-added")).unwrap();
    assert_eq!(store.config().controller_certificate(other), None);
}

#[test]
fn failed_save_keeps_committed_certificate_and_invalid_disk_input_fails_closed() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    let address = "https://ci.example/";
    let ca = ControllerCertificate::from_pem(
        &certificate(IsCa::Ca(BasicConstraints::Unconstrained)).pem(),
    )
    .unwrap();
    store.update(|c| c.add_server(address, "CI")).unwrap();
    store
        .update(|c| c.set_controller_certificate(address, Some(ca.clone())))
        .unwrap();
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(
        store.update(|c| c.set_controller_certificate(address, None)),
        Err(ConfigError::Storage)
    );
    assert_eq!(store.config().controller_certificate(address), Some(&ca));
    fs::remove_dir(&path).unwrap();
    let mut document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    document["servers"][0]["ca_certificate_pem"] = "invalid certificate".into();
    fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
    assert_eq!(
        ConfigStore::open(&path).err(),
        Some(ConfigError::InvalidCertificate)
    );
}

#[test]
fn desktop_workers_use_committed_trust_for_one_context_only() {
    use rusty_jenkins_tray::{
        credentials::{CredentialVault, Credentials},
        desktop::{
            builds::{AbortTarget, BuildActions, JenkinsBuildSource, QueueTarget},
            projects::{DiscoveryWorker, JenkinsDiscovery},
            settings::ControllerSettings,
        },
        jenkins::{DiscoveredJob, JobEntry, ReadError},
        polling::{JenkinsSource, JobKey, PollControl, PollError, Poller},
    };
    use std::{
        sync::Arc,
        thread,
        time::{Duration, Instant},
    };

    let snapshot = r#"{"name":"demo","color":"red_anime","queueItem":{"id":8},"lastBuild":{"number":42,"building":true}}"#;
    let server = tls::Server::start_with_names(
        vec![
            tls::ok(""),
            tls::ok(snapshot),
            tls::ok(r#"{"jobs":[]}"#),
            tls::response(201, "Content-Length: 0\r\n", ""),
            tls::response(200, "Content-Length: 0\r\n", ""),
            tls::response(204, "Content-Length: 0\r\n", ""),
            tls::ok(""),
        ],
        &["127.0.0.1"],
    );
    let trusted = format!("https://{}/team/", server.address);
    let other = format!("https://{}/other/", server.address);
    let key = |address: &str| JobKey {
        controller: address.into(),
        relative_url: "job/demo/".into(),
    };
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|config| {
            for address in [&trusted, &other] {
                config.add_server(address, address)?;
                config.set_selected(
                    address,
                    &[DiscoveredJob {
                        path: vec!["demo".into()],
                        job: JobEntry {
                            name: "demo".into(),
                            url: format!("{address}job/demo/"),
                            class: None,
                            color: None,
                        },
                    }],
                    true,
                )?;
            }
            config.set_controller_certificate(
                &trusted,
                Some(ControllerCertificate::from_pem(&server.root_pem)?),
            )
        })
        .unwrap();
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    vault
        .save(&trusted, &Credentials::new("user", "token").unwrap())
        .unwrap();
    let mut source = JenkinsSource::new(vault.clone(), Duration::from_secs(3));
    let mut poller = Poller::default();
    let refresh = |poller: &mut Poller, source: &mut JenkinsSource, store: &ConfigStore| {
        poller.refresh(store.config(), source, &PollControl::default(), &|| {
            Duration::ZERO
        })
    };
    let report = refresh(&mut poller, &mut source, &store);
    assert_eq!(
        report.jobs[&key(&other)].error,
        Some(PollError::Read(ReadError::Transport))
    );
    assert_eq!(
        report.jobs[&key(&trusted)].snapshot.as_ref().unwrap().name,
        "demo"
    );

    let mut settings = ControllerSettings::open(&path).unwrap();
    settings.attach_discovery(DiscoveryWorker::spawn(Box::new(JenkinsDiscovery::new(
        vault.clone(),
    ))));
    assert!(settings.select(&trusted));
    let timeout = Instant::now() + Duration::from_secs(4);
    while settings.loading {
        assert!(Instant::now() < timeout, "discovery worker did not finish");
        settings.poll_projects();
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(settings.discovery_error, None);

    let mut builds = BuildActions::new(Arc::new(JenkinsBuildSource::new(vault)));
    let target = key(&trusted);
    let finish = |builds: &mut BuildActions| {
        let timeout = Instant::now() + Duration::from_secs(4);
        while builds.pending_key().is_some() {
            assert!(Instant::now() < timeout, "build worker did not finish");
            builds.poll();
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(builds.last, Some((target.clone(), Ok(()))));
    };
    builds.request(target.clone(), store.config()).unwrap();
    finish(&mut builds);
    builds
        .request_abort(
            AbortTarget::observed(&report, &target).unwrap(),
            store.config(),
        )
        .unwrap();
    finish(&mut builds);
    builds
        .request_cancel_queue(
            QueueTarget::observed(&report, &target).unwrap(),
            store.config(),
        )
        .unwrap();
    store
        .update(|config| {
            config.remove_server(&other)?;
            config.set_controller_certificate(&trusted, None)
        })
        .unwrap();
    finish(&mut builds);
    let after = refresh(&mut poller, &mut source, &store);
    assert_eq!(
        after.jobs[&target].error,
        Some(PollError::Read(ReadError::Transport))
    );
    assert_eq!(after.jobs[&target].snapshot, None);

    let seen = server.finish();
    assert_eq!(seen.len(), 5);
    let paths = seen
        .iter()
        .map(|request| {
            request
                .split_whitespace()
                .nth(1)
                .unwrap()
                .split('?')
                .next()
                .unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        [
            "/team/job/demo/api/json",
            "/team/api/json",
            "/team/job/demo/build",
            "/team/job/demo/42/stop",
            "/team/queue/cancelItem",
        ]
    );
}

#[test]
fn configured_ca_does_not_bypass_hostname_verification() {
    use rusty_jenkins_tray::{
        credentials::CredentialVault,
        desktop::projects::{DiscoverySource, JenkinsDiscovery, ProjectsError},
        jenkins::{DiscoveryError, ReadError},
    };

    let server = tls::Server::start_with_names(vec![tls::ok(r#"{"jobs":[]}"#)], &["wrong.test"]);
    let address = format!("https://{}/team/", server.address);
    let certificate = ControllerCertificate::from_pem(&server.root_pem).unwrap();
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let mut discovery = JenkinsDiscovery::new(vault);
    assert_eq!(
        discovery.discover_with_certificate(&address, Some(&certificate), &|| false),
        Err(ProjectsError::Discovery(DiscoveryError::Read(
            ReadError::Transport
        )))
    );
    assert!(server.finish().is_empty());
}

#[test]
fn invalid_address_and_plain_http_with_a_saved_ca_fail_closed() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("settings.json");
    let pem = certificate(IsCa::Ca(BasicConstraints::Unconstrained)).pem();
    let ca = ControllerCertificate::from_pem(&pem).unwrap();
    assert_eq!(
        Configuration::default().set_controller_certificate("invalid address", Some(ca)),
        Err(ConfigError::InvalidUrl)
    );
    let document = serde_json::json!({
        "version": 1,
        "servers": [{
            "url": "http://ci.example/",
            "display_name": "HTTP",
            "selected": [],
            "ca_certificate_pem": pem,
        }]
    });
    fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
    assert_eq!(
        ConfigStore::open(&path).err(),
        Some(ConfigError::InvalidCertificate)
    );
}
