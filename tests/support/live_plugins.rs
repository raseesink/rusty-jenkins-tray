//! Optional, fully pinned plugin profile for the disposable controller.
use super::*;
use rusty_jenkins_tray::{config::ConfigStore, jenkins::DiscoveryError};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct PluginManifest {
    jenkins: String,
    roots: Vec<String>,
    plugins: Vec<PluginPin>,
}
#[derive(Deserialize)]
struct PluginPin {
    id: String,
    version: String,
    sha256: String,
    dependencies: Vec<String>,
}
#[derive(Clone, Copy)]
enum Profile {
    Hierarchy,
    Permissions,
}
impl Profile {
    fn json(self) -> &'static str {
        match self {
            Self::Hierarchy => include_str!("../fixtures/jenkins-plugins.json"),
            Self::Permissions => include_str!("../fixtures/jenkins-permissions.json"),
        }
    }
}
fn manifest() -> PluginManifest {
    manifest_for(Profile::Hierarchy)
}
fn manifest_for(profile: Profile) -> PluginManifest {
    let pin: PluginManifest = serde_json::from_str(profile.json()).unwrap();
    assert_eq!(pin.jenkins, super::pin().version);
    assert!(pin.plugins.iter().all(|plugin| {
        !plugin.version.is_empty()
            && plugin
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    }));
    let ids = pin
        .plugins
        .iter()
        .map(|p| p.id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), pin.plugins.len(), "duplicate plugin pin");
    assert!(pin.roots.iter().all(|id| ids.contains(id.as_str())));
    assert!(
        pin.plugins
            .iter()
            .all(|p| p.dependencies.iter().all(|id| ids.contains(id.as_str())))
    );
    pin
}
fn digest_matches(path: &Path, expected: &str) -> Result<bool, ()> {
    let mut file = File::open(path).map_err(|_| ())?;
    let mut digest = Sha256::new();
    let mut bytes = [0; 65536];
    loop {
        let n = file.read(&mut bytes).map_err(|_| ())?;
        if n == 0 {
            break;
        }
        digest.update(&bytes[..n]);
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
        == expected)
}
pub struct PluginSet {
    directory: PathBuf,
    profile: Profile,
}
impl PluginSet {
    pub fn from_input(directory: Option<OsString>) -> Result<Self, &'static str> {
        let directory = directory.ok_or("set RJT_LIVE_PLUGINS for the plugin profile")?;
        Self::validate(Path::new(&directory))
    }
    pub fn permissions_from_input(directory: Option<OsString>) -> Result<Self, &'static str> {
        let directory = directory.ok_or("set RJT_LIVE_PLUGINS for the permission profile")?;
        Self::permissions_validate(Path::new(&directory))
    }
    pub fn permissions_validate(directory: &Path) -> Result<Self, &'static str> {
        Self::validate_profile(directory, Profile::Permissions)
    }
    pub fn validate(directory: &Path) -> Result<Self, &'static str> {
        Self::validate_profile(directory, Profile::Hierarchy)
    }
    fn validate_profile(directory: &Path, profile: Profile) -> Result<Self, &'static str> {
        for pin in manifest_for(profile).plugins {
            if !digest_matches(&directory.join(format!("{}.jpi", pin.id)), &pin.sha256)
                .map_err(|_| "pinned plugin archive is unavailable")?
            {
                return Err("plugin archive digest differs from pin");
            }
        }
        Ok(Self {
            profile,
            directory: directory
                .canonicalize()
                .map_err(|_| "pinned plugin archive is unavailable")?,
        })
    }
    pub(super) fn install(&self, home: &Path) {
        let destination = home.join("plugins");
        install_allowlist(
            &self.directory,
            &destination,
            &manifest_for(self.profile).plugins,
        )
        .expect("verified plugin staging");
        fs::write(home.join("rjt-plugin-pin.json"), self.profile.json()).unwrap();
        fs::write(
            home.join("rjt-plugin-fixture.groovy"),
            include_str!("../fixtures/live-jenkins-plugins.groovy"),
        )
        .unwrap();
        if matches!(self.profile, Profile::Permissions) {
            fs::write(
                home.join("rjt-permission-fixture.groovy"),
                include_str!("../fixtures/live-jenkins-permissions.groovy"),
            )
            .unwrap();
        }
    }
}

fn install_allowlist(
    source: &Path,
    destination: &Path,
    pins: &[PluginPin],
) -> Result<(), &'static str> {
    fs::create_dir_all(destination).map_err(|_| "unable to stage pinned plugin")?;
    for pin in pins {
        let filename = format!("{}.jpi", pin.id);
        let staged = destination.join(format!("{filename}.part"));
        let result = (|| {
            fs::copy(source.join(&filename), &staged)
                .map_err(|_| "unable to stage pinned plugin")?;
            if !digest_matches(&staged, &pin.sha256)
                .map_err(|_| "unable to verify staged plugin")?
            {
                return Err("staged plugin digest differs from pin");
            }
            fs::rename(&staged, destination.join(filename))
                .map_err(|_| "unable to publish verified plugin")
        })();
        if let Err(error) = result {
            let _ = fs::remove_file(&staged);
            return Err(error);
        }
    }
    Ok(())
}

pub fn plugin_acceptance(runtime: Runtime, plugins: PluginSet) {
    let server = Controller::start(runtime, Some(&plugins));
    let token = server.token();
    let anonymous = server.client(None);
    let authenticated = server.client(Some(("rjt-fixture".into(), token.to_string())));
    let prefix = format!("{}job/rjt-plugin-root/", server.base);
    let branches = [
        ("main", "main", "main/"),
        ("feature%2Fone", "feature/one", "feature%252Fone/"),
        ("literal%252Fone", "literal%2Fone", "literal%25252Fone/"),
        ("rélease + 1", "rélease + 1", "r%C3%A9lease%20+%201/"),
    ];
    let mut canonical = None;
    for client in [&anonymous, &authenticated] {
        let jobs = client.discover(18).expect("complete real plugin discovery");
        assert_eq!(jobs.len(), 10, "four core and six plugin leaves");
        let urls = jobs
            .iter()
            .map(|job| job.job.url.clone())
            .collect::<BTreeSet<_>>();
        assert_eq!(urls.len(), 10);
        for side in ["left", "right"] {
            let path = ["rjt-plugin-root", side, "same"].map(String::from).to_vec();
            let leaf = jobs
                .iter()
                .find(|job| job.path == path)
                .expect("nested duplicate leaf");
            assert_eq!(leaf.job.url, format!("{prefix}job/{side}/job/same/"));
            assert!(client.snapshot(&leaf.job.url).unwrap().last_build.is_none());
        }
        for (encoded, display, relative) in branches {
            let path = ["rjt-plugin-root", "org", "repo", encoded]
                .map(String::from)
                .to_vec();
            let leaf = jobs
                .iter()
                .find(|job| job.path == path)
                .expect("real factory branch leaf");
            assert_eq!(
                leaf.job.url,
                format!("{prefix}job/org/job/repo/job/{relative}")
            );
            let snapshot = client
                .snapshot(&leaf.job.url)
                .expect("encoded real branch snapshot");
            assert_eq!(snapshot.name, encoded);
            assert_eq!(snapshot.display_name.as_deref(), Some(display));
            assert!(snapshot.last_build.is_none());
        }
        assert!(
            jobs.iter().all(|job| job.job.color.is_some()),
            "containers must not be selectable"
        );
        assert_eq!(client.discover(17), Err(DiscoveryError::LimitExceeded));
        assert_eq!(
            client.discover_until(18, &|| true),
            Err(DiscoveryError::Cancelled)
        );
        let calls = std::cell::Cell::new(0);
        assert_eq!(
            client.discover_until(18, &|| {
                calls.set(calls.get() + 1);
                calls.get() > 12
            }),
            Err(DiscoveryError::Cancelled)
        );
        if let Some(prior) = &canonical {
            assert_eq!(&jobs, prior);
        } else {
            canonical = Some(jobs);
        }
    }
    println!(
        "PASS {} active pinned plugins; nested/empty folder, organization and multibranch API traversal",
        manifest().plugins.len()
    );
    println!(
        "PASS independent slash/literal-percent/Unicode URLs, friendly labels, budgets and cancellation"
    );
    let jobs = canonical.unwrap();
    let selected = jobs
        .into_iter()
        .filter(|job| job.path.len() == 4)
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 4);
    let path = server.home.path().join("rjt-application-settings.json");
    let mut store = ConfigStore::open(&path).unwrap();
    store
        .update(|config| {
            config.add_server(&server.base, "Owned plugins")?;
            config.set_selected(&server.base, &selected, true)
        })
        .unwrap();
    let config = ConfigStore::open(&path).unwrap().config().clone();
    let expected = selected
        .iter()
        .map(|job| job.job.url.clone())
        .collect::<BTreeSet<_>>();
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    vault
        .save(
            &server.base,
            &Credentials::new("rjt-fixture", &token).unwrap(),
        )
        .unwrap();
    let mut source = RecordingSource {
        inner: JenkinsSource::new(vault, Duration::from_secs(4)),
        reads: Vec::new(),
    };
    let report = Poller::default().refresh(&config, &mut source, &PollControl::default(), &|| {
        Duration::ZERO
    });
    assert_eq!(report.jobs.len(), 4);
    assert!(!report.cancelled);
    assert!(
        report
            .jobs
            .values()
            .all(|view| view.error.is_none() && view.snapshot.is_some())
    );
    assert_eq!(
        source.reads.iter().cloned().collect::<BTreeSet<_>>(),
        expected
    );
    assert_eq!(source.reads.len(), 4);
    let by_path = report
        .jobs
        .iter()
        .map(|(key, view)| (view.path.clone(), key.relative_url.clone()))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(by_path.len(), 4);
    println!("PASS saved/reloaded distinct branch selection and production selected-only polling");
    let addr = server.addr;
    let home = server.home.path().to_owned();
    drop(server);
    assert!(!home.exists());
    assert!(TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_err());
    println!("PASS plugin-profile owned controller/home/listener cleanup");
}

#[cfg(test)]
mod review_tests {
    use super::*;
    #[test]
    fn plugin_staging_ignores_unlisted_files_and_rejects_changed_source_bytes() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let target = root.path().join("plugins");
        fs::create_dir(&source).unwrap();
        let pins = vec![PluginPin {
            id: "allowed".into(),
            version: "fixture".into(),
            sha256: "32dfcc02fe339f75e5d08db10ed9b7bbf2df6dc68ea5ae0b4ba3df3799f22a77".into(),
            dependencies: Vec::new(),
        }];
        fs::write(source.join("allowed.jpi"), b"verified fixture\n").unwrap();
        fs::write(source.join("unlisted.jpi"), b"must never be installed").unwrap();
        install_allowlist(&source, &target, &pins).unwrap();
        assert_eq!(
            fs::read(target.join("allowed.jpi")).unwrap(),
            b"verified fixture\n"
        );
        assert_eq!(fs::read_dir(&target).unwrap().count(), 1);
        assert!(!target.join("unlisted.jpi").exists());
        assert!(digest_matches(&source.join("allowed.jpi"), &pins[0].sha256).unwrap());
        fs::write(source.join("allowed.jpi"), b"changed after preflight").unwrap();
        assert_eq!(
            install_allowlist(&source, &target, &pins),
            Err("staged plugin digest differs from pin")
        );
        assert_eq!(
            fs::read(target.join("allowed.jpi")).unwrap(),
            b"verified fixture\n"
        );
        assert!(!target.join("allowed.jpi.part").exists());
        fs::remove_file(source.join("allowed.jpi")).unwrap();
        assert_eq!(
            install_allowlist(&source, &target, &pins),
            Err("unable to stage pinned plugin")
        );
        assert_eq!(
            fs::read(target.join("allowed.jpi")).unwrap(),
            b"verified fixture\n"
        );
    }
}
