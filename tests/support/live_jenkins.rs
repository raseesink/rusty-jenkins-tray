//! Disposable real-controller test infrastructure, never application services.
use reqwest::{blocking::Client, redirect::Policy};
use rusty_jenkins_tray::{
    BuildResult,
    config::Configuration,
    credentials::{BuildOptions, CredentialVault, Credentials},
    desktop::navigation::parameter_form_url,
    jenkins::{JenkinsClient, JobSnapshot, ProxyRouting, ReadError, TransportOptions},
    polling::{JenkinsSource, JobKey, JobView, PollControl, PollError, Poller, SnapshotSource},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::Read,
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;
#[path = "live_plugins.rs"]
mod plugins;
pub use plugins::{PluginSet, plugin_acceptance};
#[path = "live_permissions.rs"]
mod permissions;
pub use permissions::permission_acceptance;

#[derive(Deserialize)]
struct Pin {
    version: String,
    sha256: String,
}
fn pin() -> Pin {
    serde_json::from_str(include_str!("../fixtures/jenkins-runtime.json")).unwrap()
}
pub struct Runtime {
    java: PathBuf,
    war: PathBuf,
}
impl Runtime {
    pub fn from_inputs(
        java: Option<OsString>,
        war: Option<OsString>,
    ) -> Result<Self, &'static str> {
        let (Some(java), Some(war)) = (java, war) else {
            return Err("set RJT_LIVE_JAVA and RJT_LIVE_WAR");
        };
        Self::validate(Path::new(&java), Path::new(&war))
    }
    pub fn validate(java: &Path, war: &Path) -> Result<Self, &'static str> {
        if !java.is_file() {
            return Err("Java executable is unavailable");
        }
        if !war.is_file() {
            return Err("Jenkins WAR is unavailable");
        }
        let mut file = File::open(war).map_err(|_| "Jenkins WAR is unavailable")?;
        let mut hash = Sha256::new();
        let mut buffer = [0; 65536];
        loop {
            let n = file
                .read(&mut buffer)
                .map_err(|_| "Jenkins WAR is unreadable")?;
            if n == 0 {
                break;
            }
            hash.update(&buffer[..n]);
        }
        if hash
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
            != pin().sha256
        {
            return Err("Jenkins WAR digest differs from the pin");
        }
        Ok(Self {
            java: java
                .canonicalize()
                .map_err(|_| "Java executable is unavailable")?,
            war: war
                .canonicalize()
                .map_err(|_| "Jenkins WAR is unavailable")?,
        })
    }
}

struct Controller {
    child: Child,
    home: tempfile::TempDir,
    addr: SocketAddr,
    base: String,
    nonce: String,
    raw: Client,
}
impl Controller {
    fn start(runtime: Runtime, plugins: Option<&PluginSet>) -> Self {
        let home = tempfile::Builder::new()
            .prefix("rjt-live-jenkins-")
            .tempdir()
            .unwrap();
        let nonce = home
            .path()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let hooks = home.path().join("init.groovy.d");
        fs::create_dir(&hooks).unwrap();
        fs::write(
            hooks.join("fixture.groovy"),
            include_str!("../fixtures/live-jenkins.groovy"),
        )
        .unwrap();
        if let Some(plugins) = plugins {
            plugins.install(home.path());
        }
        let listener = TcpListener::bind("127.0.0.1:0").expect("reserve loopback port");
        let addr = listener.local_addr().unwrap();
        let log = File::create(home.path().join("controller.log")).unwrap();
        let mut command = Command::new(runtime.java);
        command
            .args([
                "-Djenkins.install.runSetupWizard=false",
                "-Djava.awt.headless=true",
                "-Dhudson.model.UsageStatistics.disabled=true",
                "-Dhudson.model.UpdateCenter.never=true",
                "-Xmx512m",
                "-jar",
            ])
            .arg(runtime.war)
            .arg("--httpListenAddress=127.0.0.1")
            .arg(format!("--httpPort={}", addr.port()))
            .arg("--prefix=/rjt")
            .arg(format!("--webroot={}", home.path().join("war").display()))
            .env("JENKINS_HOME", home.path())
            .env("RJT_FIXTURE_NONCE", &nonce)
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        drop(listener);
        let child = command.spawn().expect("start owned Java controller");
        let mut server = Self {
            child,
            home,
            addr,
            base: format!("http://{addr}/rjt/"),
            nonce,
            raw: raw_client(),
        };
        let deadline = Instant::now() + Duration::from_secs(120);
        loop {
            assert!(
                !server.home.path().join("rjt-bootstrap-failed").exists(),
                "owned controller bootstrap failed"
            );
            assert!(
                server.child.try_wait().unwrap().is_none(),
                "owned controller exited before readiness"
            );
            if server.home.path().join("rjt-token").is_file()
                && let Ok(response) = server
                    .raw
                    .get(format!(
                        "{}job/rjt-success/api/json?tree=displayName",
                        server.base
                    ))
                    .basic_auth("rjt-fixture", Some(server.token().as_str()))
                    .send()
                && response.status().is_success()
            {
                assert_eq!(
                    response
                        .headers()
                        .get("X-Jenkins")
                        .and_then(|v| v.to_str().ok()),
                    Some(pin().version.as_str()),
                    "controller version differs from pin"
                );
                let json: serde_json::Value = response_json(response);
                assert_eq!(
                    json["displayName"].as_str(),
                    Some(format!("success {}", server.nonce).as_str()),
                    "listener is not the owned fixture"
                );
                break;
            }
            assert!(
                Instant::now() < deadline,
                "owned controller readiness timed out"
            );
            thread::sleep(Duration::from_millis(100));
        }
        println!("PASS Jenkins {} owned-loopback readiness", pin().version);
        server
    }
    fn client(&self, credentials: Option<(String, String)>) -> JenkinsClient {
        JenkinsClient::with_transport(
            &self.base,
            credentials,
            Duration::from_secs(4),
            TransportOptions {
                proxy: ProxyRouting::Direct,
                ..Default::default()
            },
        )
        .unwrap()
    }
    fn token(&self) -> Zeroizing<String> {
        Zeroizing::new(fs::read_to_string(self.home.path().join("rjt-token")).unwrap())
    }
    fn job(&self, kind: &str) -> String {
        format!("{}job/rjt-{kind}/", self.base)
    }
}
impl Drop for Controller {
    fn drop(&mut self) {
        // Kill only the group/tree rooted at the child we spawned, including
        // shell build children. Never accept an external PID or controller URL.
        #[cfg(unix)]
        {
            let group = format!("-{}", self.child.id());
            let _ = Command::new("/bin/kill")
                .args(["-TERM", "--", &group])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            let deadline = Instant::now() + Duration::from_secs(2);
            while self.child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(50));
            }
            let _ = Command::new("/bin/kill")
                .args(["-KILL", "--", &group])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        #[cfg(windows)]
        {
            let _ = Command::new("taskkill")
                .args(["/PID", &self.child.id().to_string(), "/T", "/F"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn response_json(response: reqwest::blocking::Response) -> serde_json::Value {
    assert!(
        response.status().is_success(),
        "fixture JSON response status"
    );
    let mut bytes = Vec::new();
    response
        .take(65537)
        .read_to_end(&mut bytes)
        .expect("bounded fixture response");
    assert!(bytes.len() <= 65536, "fixture response exceeds limit");
    serde_json::from_slice(&bytes).expect("fixture JSON shape")
}
fn raw_client() -> Client {
    Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(4))
        .build()
        .unwrap()
}
fn observe<T>(stage: &str, mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(45);
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(Instant::now() < deadline, "timed out in {stage}");
        thread::sleep(Duration::from_millis(100));
    }
}
fn completed(client: &JenkinsClient, url: &str, number: u64, result: &str) -> JobSnapshot {
    observe("completed build observation", || {
        let snapshot = client.snapshot(url).expect("read real build snapshot");
        snapshot
            .last_build
            .as_ref()
            .filter(|b| {
                b.number == number
                    && b.building == Some(false)
                    && b.result.as_deref() == Some(result)
                    && match result {
                        "SUCCESS" => snapshot
                            .last_successful_build
                            .as_ref()
                            .is_some_and(|b| b.number == number),
                        "FAILURE" => snapshot
                            .last_failed_build
                            .as_ref()
                            .is_some_and(|b| b.number == number),
                        _ => true,
                    }
            })
            .map(|_| snapshot.clone())
    })
}
struct RecordingSource {
    inner: JenkinsSource,
    reads: Vec<String>,
}
impl SnapshotSource for RecordingSource {
    fn begin_refresh(&mut self) {
        self.inner.begin_refresh();
    }
    fn snapshot(&mut self, controller: &str, job: &str) -> Result<JobSnapshot, PollError> {
        self.reads.push(job.into());
        self.inner.snapshot(controller, job)
    }
}

pub fn acceptance(runtime: Runtime) {
    let server = Controller::start(runtime, None);
    let anonymous = server.client(None);
    let token = server.token();
    assert!(!token.trim().is_empty() && token.len() < 4096);
    let authenticated = server.client(Some(("rjt-fixture".into(), token.to_string())));
    for client in [&anonymous, &authenticated] {
        let jobs = client.discover(10).expect("discover real core jobs");
        assert_eq!(jobs.len(), 5);
        assert_eq!(
            jobs.iter()
                .map(|j| j.path.join("/"))
                .collect::<std::collections::BTreeSet<_>>(),
            [
                "rjt-success",
                "rjt-failure",
                "rjt-running",
                "rjt-queued",
                "rjt-parameter fixture",
            ]
            .map(String::from)
            .into()
        );
        let snapshot = client
            .snapshot(&server.job("success"))
            .expect("never-built snapshot");
        assert!(snapshot.last_build.is_none());
        assert!(!snapshot.has_build_parameters);
        assert_eq!(
            snapshot.display_name,
            Some(format!("success {}", server.nonce))
        );
    }
    let relative_url = "job/rjt-parameter%20fixture/";
    let job_url = format!("{}{relative_url}", server.base);
    let snapshot = anonymous
        .snapshot(&job_url)
        .expect("parameterized snapshot");
    assert!(snapshot.has_build_parameters);
    assert_eq!(snapshot.buildable, Some(true));
    let form = parameter_form_url(
        &JobKey {
            controller: server.base.clone(),
            relative_url: relative_url.into(),
        },
        &JobView {
            path: vec![snapshot.name.clone()],
            snapshot: Some(snapshot.clone()),
            last_success: None,
            error: None,
        },
    )
    .expect("monitored job form destination");
    assert_eq!(form, format!("{job_url}build"));
    let response = raw_client().get(form).send().expect("GET parameter form");
    // Jenkins sends 405 with the HTML form so API clients cannot mistake
    // the browser page for acceptance of a build.
    assert_eq!(response.status(), reqwest::StatusCode::METHOD_NOT_ALLOWED);
    let mut html = String::new();
    response
        .take(256 * 1024)
        .read_to_string(&mut html)
        .expect("read bounded fixture form");
    assert!(html.contains("RJT_FORM_VALUE") && html.contains("rjt-default"));
    let after_form = anonymous
        .snapshot(&job_url)
        .expect("snapshot after form GET");
    assert_eq!(after_form.last_build, snapshot.last_build);
    assert!(after_form.queue_item.is_none());
    println!("PASS encoded parameter form GET, fixture input and unchanged queue/history");
    assert_eq!(
        server
            .client(Some(("rjt-fixture".into(), "invalid-token".into())))
            .snapshot(&server.job("success")),
        Err(ReadError::Http(401))
    );
    println!("PASS anonymous/API-token discovery, identity, never-built and invalid-token control");

    let denied = server
        .raw
        .post(format!("{}build?delay=0sec", server.job("success")))
        .send()
        .unwrap();
    assert_eq!(
        denied.status().as_u16(),
        403,
        "anonymous write without crumb must fail"
    );
    let crumb = response_json(
        server
            .raw
            .get(format!("{}crumbIssuer/api/json", server.base))
            .send()
            .unwrap(),
    );
    let denied = server
        .raw
        .post(format!("{}build?delay=0sec", server.job("success")))
        .header(
            crumb["crumbRequestField"].as_str().unwrap(),
            crumb["crumb"].as_str().unwrap(),
        )
        .send()
        .unwrap();
    assert_eq!(
        denied.status().as_u16(),
        403,
        "crumb without session cookie must fail"
    );
    anonymous
        .trigger_build(&server.job("success"))
        .expect("anonymous production crumb/session submission");
    let success = completed(&anonymous, &server.job("success"), 1, "SUCCESS");
    assert_eq!(success.status().result, BuildResult::Successful);
    let build = success.last_build.as_ref().unwrap();
    assert!(build.timestamp.is_some() && build.duration.is_some() && build.url.is_some());
    assert!(
        build
            .actions
            .iter()
            .flatten()
            .flat_map(|a| a.causes.iter().flatten())
            .any(|c| c.short_description.is_some())
    );
    assert_eq!(
        success.last_successful_build.as_ref().map(|b| b.number),
        Some(1)
    );
    println!("PASS anonymous CSRF/session controls, successful completion and build metadata");

    authenticated
        .trigger_build_with_options(
            &server.job("failure"),
            Some(&BuildOptions::new("", "owned acceptance cause").unwrap()),
        )
        .expect("API-token submission");
    let failed = completed(&authenticated, &server.job("failure"), 1, "FAILURE");
    assert_eq!(failed.status().result, BuildResult::Failed);
    assert_eq!(failed.last_failed_build.as_ref().map(|b| b.number), Some(1));
    println!("PASS API-token submission and failed completion/history");

    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    vault
        .save(
            &server.base,
            &Credentials::new("rjt-fixture", &token).unwrap(),
        )
        .unwrap();
    let mut config = Configuration::default();
    config.add_server(&server.base, "Owned fixture").unwrap();
    let selected = authenticated
        .discover(10)
        .unwrap()
        .into_iter()
        .filter(|job| job.job.name == "rjt-success")
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    config.set_selected(&server.base, &selected, true).unwrap();
    let mut source = RecordingSource {
        inner: JenkinsSource::new(vault, Duration::from_secs(4)),
        reads: Vec::new(),
    };
    let mut poller = Poller::default();
    let report = poller.refresh(&config, &mut source, &PollControl::default(), &|| {
        Duration::ZERO
    });
    assert_eq!(report.jobs.len(), 1);
    assert_eq!(report.tray.result, BuildResult::Successful);
    assert_eq!(source.reads, vec![server.job("success")]);
    source.reads.clear();
    let cancelled = PollControl::default();
    cancelled.cancel();
    let report = poller.refresh(&config, &mut source, &cancelled, &|| Duration::ZERO);
    assert!(report.cancelled && source.reads.is_empty());
    println!("PASS production selected-only polling and cancellation");

    authenticated
        .trigger_build(&server.job("running"))
        .expect("running fixture submission");
    let running = observe("running build", || {
        authenticated
            .snapshot(&server.job("running"))
            .unwrap()
            .last_build
            .filter(|b| b.building == Some(true))
    });
    authenticated
        .abort_build(&server.job("running"), running.number)
        .expect("numbered abort acknowledgement");
    let aborted = completed(
        &authenticated,
        &server.job("running"),
        running.number,
        "ABORTED",
    );
    assert_eq!(aborted.status().result, BuildResult::Aborted);
    println!("PASS numbered abort and observed aborted completion");

    let before_queue = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    anonymous
        .trigger_build(&server.job("queued"))
        .expect("blocked fixture submission");
    let (id, queued_since) = observe("observed queue identity", || {
        anonymous
            .snapshot(&server.job("queued"))
            .unwrap()
            .queue_item
            .and_then(|q| Some((q.id?, q.in_queue_since)))
    });
    assert!(id > 0);
    let queued_since = Duration::from_millis(queued_since.expect("Jenkins queue entry time"));
    let after_queue = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    assert!(queued_since + Duration::from_millis(1) >= before_queue);
    assert!(queued_since <= after_queue);
    anonymous
        .cancel_queue_item(id)
        .expect("exact-ID queue cancellation acknowledgement");
    observe("queue removal", || {
        anonymous
            .snapshot(&server.job("queued"))
            .unwrap()
            .queue_item
            .is_none()
            .then_some(())
    });
    assert!(
        anonymous
            .snapshot(&server.job("queued"))
            .unwrap()
            .last_build
            .is_none()
    );
    println!("PASS observed queue entry time, exact-ID cancellation and subsequent absence");

    // Review probe: failure must clean an actively running build process, not
    // only an idle Java controller after all builds finished.
    #[cfg(unix)]
    let shell_pid_file = server
        .home
        .path()
        .join("workspace/rjt-running/rjt-owned-shell.pid");
    #[cfg(unix)]
    let _ = fs::remove_file(&shell_pid_file);
    authenticated
        .trigger_build(&server.job("running"))
        .expect("active cleanup fixture submission");
    observe("active build before cleanup", || {
        authenticated
            .snapshot(&server.job("running"))
            .unwrap()
            .last_build
            .filter(|build| build.number > running.number && build.building == Some(true))
    });
    #[cfg(unix)]
    let shell_pid: u32 = observe("owned build child PID", || {
        fs::read_to_string(&shell_pid_file)
            .ok()
            .and_then(|value| value.trim().parse().ok())
    });
    #[cfg(unix)]
    assert!(
        process_exists(shell_pid),
        "owned build child must be live before cleanup"
    );
    #[cfg(unix)]
    let group_pid = server.child.id();
    #[cfg(unix)]
    assert!(
        process_group_exists(group_pid),
        "owned process group must exist before cleanup"
    );
    let addr = server.addr;
    let home = server.home.path().to_owned();
    let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _owned = server;
        panic!("intentional owned-controller cleanup probe");
    }));
    assert!(unwind.is_err());
    assert!(!home.exists(), "owned home must be removed after unwind");
    assert!(
        TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_err(),
        "owned listener must be closed after unwind"
    );
    #[cfg(unix)]
    observe("owned build child removal", || {
        (!process_exists(shell_pid)).then_some(())
    });
    #[cfg(unix)]
    observe("owned process group removal", || {
        (!process_group_exists(group_pid)).then_some(())
    });
    println!("PASS active-build assertion-unwind process/home/listener cleanup");
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(unix)]
fn process_group_exists(pid: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-0", "--", &format!("-{pid}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
