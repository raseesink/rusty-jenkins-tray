use rusty_jenkins_tray::jenkins::{JenkinsClient, ReadError, TriggerError};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

struct Server {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Server {
    fn new(responses: Vec<String>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/jenkins/", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = requests.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let handle = thread::spawn(move || {
            let mut responses = responses.into_iter();
            while !stopping.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        // macOS can inherit the listener's nonblocking mode.
                        stream.set_nonblocking(false).unwrap();
                        stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .unwrap();
                        let mut bytes = Vec::new();
                        while !bytes.ends_with(b"\r\n\r\n") {
                            let mut b = [0];
                            if stream.read_exact(&mut b).is_err() {
                                break;
                            }
                            bytes.push(b[0]);
                        }
                        let head = String::from_utf8(bytes.clone()).unwrap();
                        let length = head
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|n| n.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        let mut body = vec![0; length];
                        if length > 0 {
                            stream.read_exact(&mut body).unwrap();
                            bytes.extend(body);
                        }
                        seen.lock().unwrap().push(String::from_utf8(bytes).unwrap());
                        let _ = stream.write_all(responses.next().unwrap_or_default().as_bytes());
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(1))
                    }
                    Err(e) => panic!("{e}"),
                }
            }
        });
        Self {
            base,
            requests,
            stop,
            thread: Some(handle),
        }
    }
    fn client(&self, token: bool) -> JenkinsClient {
        JenkinsClient::new(
            &self.base,
            token.then(|| ("user".into(), "token".into())),
            Duration::from_millis(200),
        )
        .unwrap()
    }
    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.thread.take().unwrap().join().unwrap();
    }
}
fn response(status: u16, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n{body}",
        body.len()
    )
}
fn crumb(field: &str, value: &str) -> String {
    serde_json::json!({"crumbRequestField":field,"crumb":value}).to_string()
}

struct HeldPost {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
    responded: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    release: Option<std::sync::mpsc::Sender<()>>,
    thread: Option<thread::JoinHandle<()>>,
}
impl HeldPost {
    fn new(status: u16) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/jenkins/", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = requests.clone();
        let responded = Arc::new(AtomicBool::new(false));
        let response_sent = responded.clone();
        let finished = Arc::new(AtomicBool::new(false));
        let done = finished.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let (release, held) = std::sync::mpsc::channel();
        let handle = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                if stopping.load(Ordering::Acquire) {
                    done.store(true, Ordering::Release);
                    return;
                }
                assert!(
                    Instant::now() < deadline,
                    "fixture did not receive a connection"
                );
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(1))
                    }
                    Err(e) => panic!("fixture accept failed: {e}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            stream
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
                assert!(request.len() < 65536, "fixture request header limit");
            }
            seen.lock()
                .unwrap()
                .push(String::from_utf8(request).unwrap());
            // A watchdog prevents a broken timeout implementation hanging the suite.
            // A successful timeout must be observed before this channel is released.
            let _ = held.recv_timeout(Duration::from_secs(5));
            response_sent.store(true, Ordering::Release);
            let _ = stream.write_all(response(status, "", "").as_bytes());
            assert!(
                matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock),
                "uncertain POST must not be replayed"
            );
            done.store(true, Ordering::Release);
        });
        Self {
            base,
            requests,
            responded,
            finished,
            stop,
            release: Some(release),
            thread: Some(handle),
        }
    }
    fn stop_and_join(&mut self) -> thread::Result<()> {
        self.stop.store(true, Ordering::Release);
        if let Some(release) = self.release.take() {
            let _ = release.send(());
        }
        self.thread.take().map_or(Ok(()), |handle| handle.join())
    }
    fn finish(&mut self) {
        self.stop_and_join().unwrap();
        assert!(self.finished.load(Ordering::Acquire));
    }
}
impl Drop for HeldPost {
    fn drop(&mut self) {
        // Do not double-panic during an assertion unwind; success checks join explicitly.
        let _ = self.stop_and_join();
    }
}
#[test]
fn queue_cancellation_posts_exact_controller_identity_with_existing_authentication() {
    for authenticated in [false, true] {
        for id in [1, 42, i64::MAX as u64] {
            let mut responses = Vec::new();
            if !authenticated {
                responses.push(response(
                    200,
                    "Set-Cookie: sid=queue; Path=/jenkins/; HttpOnly\r\n",
                    &crumb("Jenkins-Crumb", "queue-crumb"),
                ));
            }
            responses.push(response(204, "", ""));
            let s = Server::new(responses);
            s.client(authenticated).cancel_queue_item(id).unwrap();
            let requests = s.requests();
            assert_eq!(requests.len(), if authenticated { 1 } else { 2 });
            let post = requests.last().unwrap();
            assert!(post.starts_with(&format!(
                "POST /jenkins/queue/cancelItem?id={id} HTTP/1.1\r\n"
            )));
            let post = post.to_lowercase();
            assert_eq!(
                post.contains("authorization: basic dxnlcjp0b2tlbg=="),
                authenticated
            );
            assert_eq!(post.contains("jenkins-crumb: queue-crumb"), !authenticated);
            assert_eq!(post.contains("cookie: sid=queue"), !authenticated);
            assert!(post.ends_with("\r\n\r\n"));
            assert!(!post.contains("token=") && !post.contains("cause="));
            if !authenticated {
                assert!(requests[0].starts_with("GET /jenkins/crumbIssuer/api/json HTTP/1.1\r\n"));
            }
        }
    }
}
#[test]
fn queue_cancellation_rejects_unsupported_ids_without_preparation_or_post() {
    let s = Server::new(vec![]);
    for authenticated in [false, true] {
        for id in [0, i64::MAX as u64 + 1, u64::MAX] {
            assert_eq!(
                s.client(authenticated).cancel_queue_item(id),
                Err(TriggerError::InvalidQueueId)
            );
        }
    }
    assert!(s.requests().is_empty());
}
#[test]
fn queue_cancellation_accepts_only_204_without_following_redirects_or_swallowing_404() {
    for code in [
        200, 201, 202, 204, 301, 302, 303, 307, 308, 401, 403, 404, 422, 500,
    ] {
        let s = Server::new(vec![response(
            code,
            "Location: /jenkins/login?secret\r\n",
            if code == 204 { "" } else { "secret-body" },
        )]);
        let result = s.client(true).cancel_queue_item(42);
        assert_eq!(
            result,
            if code == 204 {
                Ok(())
            } else {
                Err(TriggerError::Http(code))
            }
        );
        assert!(!format!("{result:?}").contains("secret"));
        assert_eq!(s.requests().len(), 1);
    }
}
#[test]
fn queue_cancellation_handles_disabled_crumbs_and_never_posts_after_preparation_failure() {
    let s = Server::new(vec![response(404, "", ""), response(204, "", "")]);
    s.client(false).cancel_queue_item(42).unwrap();
    assert_eq!(s.requests().len(), 2);
    assert!(!s.requests()[1].to_lowercase().contains("jenkins-crumb"));
    for (wire, error) in [
        (
            response(403, "", "secret"),
            TriggerError::Preparation(ReadError::Http(403)),
        ),
        (
            response(200, "", "bad"),
            TriggerError::Preparation(ReadError::InvalidPayload),
        ),
        (
            response(200, "", &crumb("Host", "secret")),
            TriggerError::InvalidCrumb,
        ),
        (
            String::new(),
            TriggerError::Preparation(ReadError::Transport),
        ),
    ] {
        let s = Server::new(vec![wire]);
        assert_eq!(s.client(false).cancel_queue_item(42), Err(error));
        assert_eq!(s.requests().len(), 1);
        assert!(s.requests()[0].starts_with("GET /jenkins/crumbIssuer/"));
    }
}
#[test]
fn queue_cancellation_lost_post_response_is_uncertain_without_replay() {
    let s = Server::new(vec![String::new()]);
    assert_eq!(
        s.client(true).cancel_queue_item(42),
        Err(TriggerError::Uncertain)
    );
    thread::sleep(Duration::from_millis(30));
    assert_eq!(s.requests().len(), 1);
}
#[test]
fn queue_cancellation_preserves_root_nested_and_encoded_controller_contexts() {
    for context in ["", "ci/team", "ci/team/", "ci/team%20space/"] {
        let s = Server::new(vec![response(204, "", "")]);
        let mut base = reqwest::Url::parse(&s.base).unwrap();
        base.set_path(context);
        let client = JenkinsClient::new(
            base.as_str(),
            Some(("user".into(), "token".into())),
            Duration::from_millis(200),
        )
        .unwrap();
        client.cancel_queue_item(9_007_199_254_740_993).unwrap();
        let prefix = if context.is_empty() {
            String::new()
        } else {
            format!("{}/", context.trim_end_matches('/'))
        };
        let requests = s.requests();
        assert_eq!(requests.len(), 1);
        assert!(requests[0].starts_with(&format!(
            "POST /{prefix}queue/cancelItem?id=9007199254740993 HTTP/1.1\r\n"
        )));
    }
}
#[test]
fn token_posts_exact_encoded_job_once_and_only_201_202_are_accepted() {
    for code in [201, 202, 200, 302, 401, 403, 404, 500] {
        let s = Server::new(vec![response(
            code,
            "Location: https://foreign.example/\r\n",
            "secret-body",
        )]);
        let result = s
            .client(true)
            .trigger_build(&format!("{}job/team/job/feature%2Fmain/", s.base));
        assert_eq!(
            result,
            if [201, 202].contains(&code) {
                Ok(())
            } else {
                Err(TriggerError::Http(code))
            }
        );
        let requests = s.requests();
        assert_eq!(requests.len(), 1);
        assert!(requests[0].starts_with(
            "POST /jenkins/job/team/job/feature%2Fmain/build?delay=0sec HTTP/1.1\r\n"
        ));
        assert!(
            requests[0]
                .to_lowercase()
                .contains("authorization: basic dxnlcjp0b2tlbg==")
        );
    }
}
#[test]
fn anonymous_crumb_session_and_disabled_issuer() {
    for disabled in [false, true] {
        let first = if disabled {
            response(404, "", "")
        } else {
            response(
                200,
                "Set-Cookie: JSESSIONID=fixture; Path=/jenkins/; HttpOnly\r\n",
                &crumb("Jenkins-Crumb", "crumb-value"),
            )
        };
        let s = Server::new(vec![first, response(201, "", "")]);
        assert_eq!(
            s.client(false).trigger_build(&format!("{}job/api", s.base)),
            Ok(())
        );
        let requests = s.requests();
        assert_eq!(requests.len(), 2);
        assert!(requests[0].starts_with("GET /jenkins/crumbIssuer/api/json HTTP/1.1\r\n"));
        let post = requests[1].to_lowercase();
        assert!(!post.contains("authorization:"));
        assert_eq!(post.contains("jenkins-crumb: crumb-value"), !disabled);
        assert_eq!(post.contains("cookie: jsessionid=fixture"), !disabled);
    }
}
#[test]
fn preparation_rejects_http_payload_and_header_failures_without_posting() {
    let mut cases = vec![
        (
            response(403, "", "secret"),
            TriggerError::Preparation(ReadError::Http(403)),
        ),
        (
            response(302, "Location: https://evil.example/\r\n", ""),
            TriggerError::Preparation(ReadError::Http(302)),
        ),
        (
            response(200, "", "invalid"),
            TriggerError::Preparation(ReadError::InvalidPayload),
        ),
        (
            response(200, "", &"x".repeat(65537)),
            TriggerError::Preparation(ReadError::BodyTooLarge),
        ),
    ];
    for (field, value) in [
        ("", "crumb"),
        ("bad field", "crumb"),
        ("Jenkins-Crumb", ""),
        ("Jenkins-Crumb", "line\nsecret"),
        ("Authorization", "secret"),
        ("Host", "evil.example"),
        ("Cookie", "secret"),
        ("Content-Length", "12"),
        ("Connection", "upgrade"),
        ("Transfer-Encoding", "chunked"),
        ("Proxy-Authorization", "secret"),
        ("Upgrade", "h2c"),
        ("TE", "trailers"),
        ("Trailer", "secret"),
    ] {
        cases.push((
            response(200, "", &crumb(field, value)),
            TriggerError::InvalidCrumb,
        ));
    }
    for (wire, expected) in cases {
        let s = Server::new(vec![wire]);
        let result = s
            .client(false)
            .trigger_build(&format!("{}job/api/", s.base));
        assert_eq!(result, Err(expected));
        assert_eq!(s.requests().len(), 1);
        assert!(!format!("{result:?}").contains("secret"));
    }
}
#[test]
fn dropped_post_response_is_uncertain_and_never_retried() {
    let s = Server::new(vec![String::new()]);
    assert_eq!(
        s.client(true).trigger_build(&format!("{}job/api/", s.base)),
        Err(TriggerError::Uncertain)
    );
    thread::sleep(Duration::from_millis(30));
    assert_eq!(s.requests().len(), 1);
    let s = Server::new(vec![String::new()]);
    assert_eq!(
        s.client(false)
            .trigger_build(&format!("{}job/api/", s.base)),
        Err(TriggerError::Preparation(ReadError::Transport))
    );
    assert_eq!(s.requests().len(), 1);
}
#[test]
fn invalid_destinations_send_neither_crumb_nor_post() {
    let s = Server::new(vec![]);
    let c = s.client(false);
    for url in [
        "https://foreign.example/job/api/".to_owned(),
        format!("{}../job/api/", s.base),
        format!("{}job/api/?secret", s.base),
        format!("{}job/api/#secret", s.base),
        "http://user:secret@127.0.0.1/".into(),
    ] {
        assert_eq!(
            c.trigger_build(&url),
            Err(TriggerError::Preparation(ReadError::InvalidUrl))
        );
    }
    assert!(s.requests().is_empty());
}
#[test]
fn crumb_exact_bound_and_truncated_body_are_distinguished() {
    let mut body = crumb("X-Custom-Crumb", "value");
    body.push_str(&" ".repeat(65536 - body.len()));
    let s = Server::new(vec![response(200, "", &body), response(202, "", "")]);
    assert_eq!(
        s.client(false)
            .trigger_build(&format!("{}job/api/", s.base)),
        Ok(())
    );
    let s = Server::new(vec![
        "HTTP/1.1 200 OK\r\nContent-Length: 999\r\nConnection: close\r\n\r\n{}".into(),
    ]);
    let started = Instant::now();
    assert_eq!(
        s.client(false)
            .trigger_build(&format!("{}job/api/", s.base)),
        Err(TriggerError::Preparation(ReadError::Transport))
    );
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn direct_build_api_rejects_encoded_traversal_and_controller_root() {
    let s = Server::new(vec![]);
    for path in [
        "",
        "job/%2e%2e%2f..%2foutside/",
        "job/folder%5c..%5coutside/",
    ] {
        assert_eq!(
            s.client(true).trigger_build(&format!("{}{path}", s.base)),
            Err(TriggerError::Preparation(ReadError::InvalidUrl))
        );
    }
    assert!(s.requests().is_empty());
}
#[test]
fn crumb_cannot_override_proxy_routing_or_use_a_blank_value() {
    for (field, value) in [
        ("Forwarded", "host=evil.example"),
        ("X-Forwarded-Host", "evil.example"),
        ("X-Original-URL", "/outside"),
        ("X-Rewrite-URL", "/outside"),
        ("Proxy-Connection", "keep-alive"),
        ("Jenkins-Crumb", "   "),
    ] {
        let s = Server::new(vec![response(200, "", &crumb(field, value))]);
        assert_eq!(
            s.client(false)
                .trigger_build(&format!("{}job/api/", s.base)),
            Err(TriggerError::InvalidCrumb)
        );
        assert_eq!(s.requests().len(), 1);
    }
}
#[test]
fn delayed_post_times_out_as_uncertain_without_replay() {
    for cancel_queue in [false, true] {
        let mut server = HeldPost::new(if cancel_queue { 204 } else { 201 });
        let client = JenkinsClient::new(
            &server.base,
            Some(("user".into(), "token".into())),
            Duration::from_millis(200),
        )
        .unwrap();
        assert_eq!(
            if cancel_queue {
                client.cancel_queue_item(42)
            } else {
                client.trigger_build(&format!("{}job/api/", server.base))
            },
            Err(TriggerError::Uncertain)
        );
        assert!(
            !server.responded.load(Ordering::Acquire),
            "timeout must precede release of the response"
        );
        let requests = server.requests.lock().unwrap();
        assert_eq!(requests.len(), 1, "a real POST must have been admitted");
        assert!(requests[0].starts_with(if cancel_queue {
            "POST /jenkins/queue/cancelItem?id=42 HTTP/1.1"
        } else {
            "POST /jenkins/job/api/build?delay=0sec HTTP/1.1"
        }));
        drop(requests);
        server.finish();
    }
}

#[test]
fn held_post_fixture_releases_and_joins_on_assertion_unwind() {
    for cancel_queue in [false, true] {
        let mut finished = None;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let server = HeldPost::new(if cancel_queue { 204 } else { 201 });
            finished = Some(server.finished.clone());
            let client = JenkinsClient::new(
                &server.base,
                Some(("user".into(), "token".into())),
                Duration::from_millis(200),
            )
            .unwrap();
            let _ = if cancel_queue {
                client.cancel_queue_item(42)
            } else {
                client.trigger_build(&format!("{}job/api/", server.base))
            };
            assert_eq!(server.requests.lock().unwrap().len(), 1);
            panic!("synthetic fixture assertion failure");
        }));
        assert!(result.is_err());
        assert!(finished.unwrap().load(Ordering::Acquire));
    }
}

#[test]
fn held_post_fixture_can_be_dropped_before_a_client_connects() {
    let server = HeldPost::new(201);
    let finished = server.finished.clone();
    drop(server);
    assert!(finished.load(Ordering::Acquire));
}

#[test]
fn project_options_are_encoded_in_body_without_changing_csrf_or_one_shot_rules() {
    use rusty_jenkins_tray::credentials::BuildOptions;
    for authenticated in [false, true] {
        let mut responses = Vec::new();
        if !authenticated {
            responses.push(response(
                200,
                "Set-Cookie: sid=fixture; Path=/\r\n",
                &crumb("Jenkins-Crumb", "value"),
            ));
        }
        responses.push(response(201, "", ""));
        let s = Server::new(responses);
        let options = BuildOptions::new("job &token=+秘密", "Tray & + / ✓").unwrap();
        s.client(authenticated)
            .trigger_build_with_options(
                &format!("{}job/team/job/feature%2Fmain/", s.base),
                Some(&options),
            )
            .unwrap();
        let requests = s.requests();
        let post = requests.last().unwrap();
        assert!(post.starts_with(
            "POST /jenkins/job/team/job/feature%2Fmain/build?delay=0sec HTTP/1.1\r\n"
        ));
        let body = post.split("\r\n\r\n").nth(1).unwrap();
        let fields = reqwest::Url::parse(&format!("http://fixture/?{body}"))
            .unwrap()
            .query_pairs()
            .into_owned()
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(fields["token"], options.token());
        assert_eq!(fields["cause"], options.cause());
        if !authenticated {
            assert!(
                post.to_lowercase().contains("jenkins-crumb: value")
                    && post.contains("sid=fixture")
            );
        }
        assert_eq!(requests.len(), if authenticated { 1 } else { 2 });
    }
    let s = Server::new(vec![response(202, "", "")]);
    s.client(true)
        .trigger_build_with_options(
            &format!("{}job/a/", s.base),
            Some(&BuildOptions::new("", "Cause only").unwrap()),
        )
        .unwrap();
    assert!(s.requests()[0].ends_with("cause=Cause+only"));
    assert!(!s.requests()[0].contains("&token="));
    let s = Server::new(vec![String::new()]);
    assert_eq!(
        s.client(true).trigger_build_with_options(
            &format!("{}job/a/", s.base),
            Some(&BuildOptions::new("token", "").unwrap())
        ),
        Err(TriggerError::Uncertain)
    );
    assert_eq!(s.requests().len(), 1);
}

#[test]
fn build_source_resolves_saved_job_options_and_fails_before_network_on_corruption() {
    use keyring_core::api::CredentialStoreApi;
    use rusty_jenkins_tray::{
        credentials::{
            BUILD_OPTIONS_SERVICE, BuildOptions, ClientError, CredentialError, CredentialVault,
            Credentials, build_options_identity,
        },
        desktop::builds::{BuildError, BuildSource, JenkinsBuildSource},
        polling::JobKey,
    };
    let s = Server::new(vec![response(201, "", "")]);
    let store = keyring_core::mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store.clone());
    let key = JobKey {
        controller: s.base.clone(),
        relative_url: "job/team/job/main%2Fbranch/".into(),
    };
    let id = build_options_identity(&key.controller, &key.relative_url).unwrap();
    vault
        .save(&s.base, &Credentials::new("user", "api-token").unwrap())
        .unwrap();
    vault
        .save_build_options(&id, &BuildOptions::new("build-token", "Via Tray").unwrap())
        .unwrap();
    let source = JenkinsBuildSource::new(vault);
    source.trigger(&key).unwrap();
    let requests = s.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].ends_with("token=build-token&cause=Via+Tray"));
    let entry = store
        .search(&std::collections::HashMap::from([(
            "service",
            BUILD_OPTIONS_SERVICE,
        )]))
        .unwrap()
        .pop()
        .unwrap();
    entry.set_secret(b"corrupt").unwrap();
    assert_eq!(
        source.trigger(&key),
        Err(BuildError::Client(ClientError::Credentials(
            CredentialError::Corrupt
        )))
    );
    assert_eq!(s.requests().len(), 1);
}

#[test]
fn abort_posts_only_the_numbered_encoded_build_and_preserves_auth_and_anonymous_sessions() {
    for authenticated in [false, true] {
        let mut responses = Vec::new();
        if !authenticated {
            responses.push(response(
                200,
                "Set-Cookie: sid=abort; Path=/\r\n",
                &crumb("Jenkins-Crumb", "abort-crumb"),
            ));
        }
        responses.push(response(202, "", ""));
        let s = Server::new(responses);
        s.client(authenticated)
            .abort_build(&format!("{}job/team/job/feature%2Fmain/", s.base), 42)
            .unwrap();
        let requests = s.requests();
        let post = requests.last().unwrap();
        assert!(post.starts_with("POST /jenkins/job/team/job/feature%2Fmain/42/stop HTTP/1.1\r\n"));
        assert!(
            !post.contains("lastBuild")
                && !post.contains("delay=")
                && !post.contains("token=")
                && !post.contains("cause=")
        );
        assert_eq!(requests.len(), if authenticated { 1 } else { 2 });
        if authenticated {
            assert!(post.to_lowercase().contains("authorization: basic"));
        } else {
            assert!(
                post.to_lowercase().contains("jenkins-crumb: abort-crumb")
                    && post.contains("sid=abort")
            );
        }
    }
    for code in [200, 204] {
        let s = Server::new(vec![response(code, "", "")]);
        s.client(true)
            .abort_build(&format!("{}job/a/", s.base), u64::MAX)
            .unwrap();
        assert!(s.requests()[0].contains(&format!("/{}/stop HTTP", u64::MAX)));
    }
}
#[test]
fn abort_acknowledges_only_expected_redirect_destinations_without_following() {
    for code in [302, 303] {
        for location in [".", "..", "/jenkins/job/a/42/", "/jenkins/job/a/"] {
            let s = Server::new(vec![response(
                code,
                &format!("Location: {location}\r\n"),
                "",
            )]);
            s.client(true)
                .abort_build(&format!("{}job/a/", s.base), 42)
                .unwrap();
            assert_eq!(s.requests().len(), 1);
        }
        for location in [
            "",
            "/login",
            "/jenkins/",
            "/jenkins/job/a/43/",
            "/jenkins/job/a/42/?login=true",
            "https://foreign.invalid/",
            "http://user:secret@foreign.invalid/",
            "http://[",
            "é",
        ] {
            let s = Server::new(vec![response(
                code,
                &format!("Location: {location}\r\n"),
                "",
            )]);
            assert_eq!(
                s.client(true).abort_build(&format!("{}job/a/", s.base), 42),
                Err(TriggerError::Http(code))
            );
            assert_eq!(s.requests().len(), 1);
        }
        let s = Server::new(vec![response(code, "", "")]);
        assert_eq!(
            s.client(true).abort_build(&format!("{}job/a/", s.base), 42),
            Err(TriggerError::Http(code))
        );
    }
}
#[test]
fn abort_invalid_preparation_http_failures_and_lost_response_never_replay() {
    let s = Server::new(vec![]);
    let client = s.client(false);
    for resource in [
        s.base.clone(),
        "https://foreign.invalid/job/a/".into(),
        format!("{}job/a/?secret=token", s.base),
        format!("{}job/a/#fragment", s.base),
    ] {
        assert_eq!(
            client.abort_build(&resource, 42),
            Err(TriggerError::Preparation(ReadError::InvalidUrl))
        );
    }
    assert_eq!(
        client.abort_build(&format!("{}job/a/", s.base), 0),
        Err(TriggerError::Preparation(ReadError::InvalidUrl))
    );
    assert!(s.requests().is_empty());
    for code in [201, 301, 307, 308, 401, 403, 404, 500] {
        let s = Server::new(vec![response(code, "Location: /login\r\n", "")]);
        assert_eq!(
            s.client(true).abort_build(&format!("{}job/a/", s.base), 42),
            Err(TriggerError::Http(code))
        );
        assert_eq!(s.requests().len(), 1);
    }
    let s = Server::new(vec![response(403, "", "")]);
    assert_eq!(
        s.client(false)
            .abort_build(&format!("{}job/a/", s.base), 42),
        Err(TriggerError::Preparation(ReadError::Http(403)))
    );
    assert_eq!(s.requests().len(), 1);
    let s = Server::new(vec![String::new()]);
    assert_eq!(
        s.client(true).abort_build(&format!("{}job/a/", s.base), 42),
        Err(TriggerError::Uncertain)
    );
    assert_eq!(s.requests().len(), 1);
}

#[test]
fn abort_source_uses_only_controller_credentials_and_stops_before_network_on_vault_failure() {
    use keyring_core::api::CredentialStoreApi;
    use rusty_jenkins_tray::{
        credentials::{
            BUILD_OPTIONS_SERVICE, BuildOptions, ClientError, CredentialError, CredentialVault,
            Credentials, SERVICE, build_options_identity,
        },
        desktop::builds::{BuildError, BuildSource, JenkinsBuildSource},
        polling::JobKey,
    };
    let s = Server::new(vec![response(200, "", "")]);
    let store = keyring_core::mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store.clone());
    let key = JobKey {
        controller: s.base.clone(),
        relative_url: "job/team/job/branch%2Fmain/".into(),
    };
    vault
        .save(&s.base, &Credentials::new("user", "api-token").unwrap())
        .unwrap();
    vault
        .save_build_options(
            &build_options_identity(&key.controller, &key.relative_url).unwrap(),
            &BuildOptions::new("job-secret", "cause").unwrap(),
        )
        .unwrap();
    let options = store
        .search(&std::collections::HashMap::from([(
            "service",
            BUILD_OPTIONS_SERVICE,
        )]))
        .unwrap()
        .pop()
        .unwrap();
    options.set_secret(b"corrupt build-only options").unwrap();
    let credential = store
        .search(&std::collections::HashMap::from([("service", SERVICE)]))
        .unwrap()
        .pop()
        .unwrap();
    credential
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .unwrap()
        .set_error(keyring_core::Error::PlatformFailure(Box::new(
            std::io::Error::other("private-token"),
        )));
    let source = JenkinsBuildSource::new(vault);
    assert_eq!(
        source.abort(&key, 42),
        Err(BuildError::Client(ClientError::Credentials(
            CredentialError::Unavailable
        )))
    );
    assert!(s.requests().is_empty());
    source.abort(&key, 42).unwrap();
    assert_eq!(s.requests().len(), 1);
    assert!(!s.requests()[0].contains("job-secret") && !s.requests()[0].contains("cause="));
    let mut invalid = key;
    invalid.relative_url = "../outside/".into();
    assert_eq!(source.abort(&invalid, 42), Err(BuildError::InvalidJob));
}

#[test]
fn abort_rejects_ambiguous_multiple_location_headers_without_following_any_of_them() {
    for code in [302, 303] {
        for second in ["/jenkins/job/a/42/", "https://foreign.invalid/"] {
            let s = Server::new(vec![response(
                code,
                &format!("Location: /jenkins/job/a/42/\r\nLocation: {second}\r\n"),
                "",
            )]);
            assert_eq!(
                s.client(true).abort_build(&format!("{}job/a/", s.base), 42),
                Err(TriggerError::Http(code))
            );
            assert_eq!(s.requests().len(), 1);
        }
    }
}

#[test]
fn queue_source_uses_only_controller_credentials_and_stops_before_network_on_vault_failure() {
    use keyring_core::api::CredentialStoreApi;
    use rusty_jenkins_tray::{
        credentials::{
            BUILD_OPTIONS_SERVICE, BuildOptions, ClientError, CredentialError, CredentialVault,
            Credentials, SERVICE, build_options_identity,
        },
        desktop::builds::{BuildError, BuildSource, JenkinsBuildSource},
        polling::JobKey,
    };
    let s = Server::new(vec![
        response(204, "", ""),
        response(403, "", "secret-body"),
    ]);
    let store = keyring_core::mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(store.clone());
    let key = JobKey {
        controller: s.base.clone(),
        relative_url: "job/team/job/branch%2Fmain/".into(),
    };
    vault
        .save(&s.base, &Credentials::new("user", "api-token").unwrap())
        .unwrap();
    vault
        .save_build_options(
            &build_options_identity(&key.controller, &key.relative_url).unwrap(),
            &BuildOptions::new("job-secret", "cause").unwrap(),
        )
        .unwrap();
    let options = store
        .search(&std::collections::HashMap::from([(
            "service",
            BUILD_OPTIONS_SERVICE,
        )]))
        .unwrap()
        .pop()
        .unwrap();
    options.set_secret(b"corrupt build-only options").unwrap();
    let credential = store
        .search(&std::collections::HashMap::from([("service", SERVICE)]))
        .unwrap()
        .pop()
        .unwrap();
    credential
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .unwrap()
        .set_error(keyring_core::Error::PlatformFailure(Box::new(
            std::io::Error::other("private-token"),
        )));
    let source = JenkinsBuildSource::new(vault);
    assert_eq!(
        source.cancel_queue(&key, 42),
        Err(BuildError::Client(ClientError::Credentials(
            CredentialError::Unavailable
        )))
    );
    assert!(s.requests().is_empty());
    source.cancel_queue(&key, 42).unwrap();
    assert_eq!(s.requests().len(), 1);
    assert!(!s.requests()[0].contains("job-secret") && !s.requests()[0].contains("cause="));
    assert!(s.requests()[0].starts_with("POST /jenkins/queue/cancelItem?id=42 HTTP/1.1\r\n"));
    assert_eq!(
        source.cancel_queue(&key, 42),
        Err(BuildError::Trigger(TriggerError::Http(403)))
    );
    assert_eq!(s.requests().len(), 2);
    let mut invalid = key;
    invalid.relative_url = "../outside/".into();
    assert_eq!(
        source.cancel_queue(&invalid, 42),
        Err(BuildError::InvalidJob)
    );
}
