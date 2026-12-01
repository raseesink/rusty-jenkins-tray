use rusty_jenkins_tray::{
    BuildResult,
    jenkins::{JenkinsClient, JobSnapshot, ProxyRouting, ReadError, TransportOptions},
};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread::{self, JoinHandle},
    time::Duration,
};

fn fixture(response: String, delay: Duration) -> (String, JoinHandle<String>) {
    streamed_fixture(String::new(), response, delay)
}

fn streamed_fixture(
    prefix: String,
    suffix: String,
    delay: Duration,
) -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/jenkins/", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            stream.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        let _ = stream.write_all(prefix.as_bytes());
        thread::sleep(delay);
        let _ = stream.write_all(suffix.as_bytes());
        String::from_utf8(request).unwrap()
    });
    (url, handle)
}

fn response(status: u16, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn client(base: &str) -> JenkinsClient {
    JenkinsClient::new(base, None, Duration::from_secs(2)).unwrap()
}

#[test]
fn transport_initialization_errors_are_redacted() {
    let outcome = JenkinsClient::with_transport(
        "https://ci.example/",
        Some(("user".into(), "secret-token".into())),
        Duration::from_secs(1),
        TransportOptions {
            roots: vec![reqwest::Certificate::from_der(b"invalid synthetic root").unwrap()],
            ..Default::default()
        },
    );
    assert_eq!(outcome.err(), Some(ReadError::Transport));
}

#[test]
fn lists_typed_children_and_sends_token_to_the_context_api() {
    let body = r#"{"jobs":[{"name":"folder","url":"https://ci/job/folder/","_class":"com.cloudbees.hudson.plugins.folder.Folder"},{"name":"pipeline","url":"https://ci/job/pipeline/","_class":"org.jenkinsci.plugins.workflow.multibranch.WorkflowMultiBranchProject"},{"name":"leaf","url":"https://ci/job/leaf/"}],"future":true}"#;
    let (url, server) = fixture(response(200, body), Duration::ZERO);
    let api = JenkinsClient::new(
        url.trim_end_matches('/'),
        Some(("user".into(), "token".into())),
        Duration::from_secs(2),
    )
    .unwrap();
    let jobs = api.children(&url).unwrap();
    assert_eq!(jobs.len(), 3);
    assert_eq!(jobs[0].name, "folder");
    assert_eq!(jobs[0].url, "https://ci/job/folder/");
    assert_eq!(
        jobs[1].class.as_deref(),
        Some("org.jenkinsci.plugins.workflow.multibranch.WorkflowMultiBranchProject")
    );
    assert_eq!(jobs[2].class, None);
    let request = server.join().unwrap();
    assert!(
        request.starts_with(
            "GET /jenkins/api/json?tree=jobs%5Bname%2Curl%2C_class%2Ccolor%5D HTTP/1.1\r\n"
        ),
        "{request}"
    );
    let authorization = request.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("authorization")
            .then_some(value.trim())
    });
    assert_eq!(authorization, Some("Basic dXNlcjp0b2tlbg=="));
}

#[test]
fn reads_rich_snapshot_preserving_encoded_job_path_and_optional_history() {
    let body = r#"{"name":"feature/main","color":"red_anime","queueItem":{"stuck":true,"why":"Waiting for an executor"},"lastBuild":{"number":42,"timestamp":1700000000000,"duration":123,"estimatedDuration":456,"result":null,"building":true,"url":"https://ci/job/a/42/","description":"Building release"},"lastSuccessfulBuild":{"number":40,"result":"SUCCESS"},"lastFailedBuild":{"number":41,"result":"FAILURE"}}"#;
    let (url, server) = fixture(response(200, body), Duration::ZERO);
    let snapshot = client(&url)
        .snapshot(&format!("{url}job/feature%2Fmain"))
        .unwrap();
    assert_eq!(snapshot.name, "feature/main");
    assert_eq!(
        snapshot.queue_item.as_ref().unwrap().why.as_deref(),
        Some("Waiting for an executor")
    );
    assert_eq!(
        snapshot.status(),
        rusty_jenkins_tray::BuildStatus {
            result: BuildResult::Failed,
            building: true,
            stuck: true
        }
    );
    let build = snapshot.last_build.unwrap();
    assert_eq!(
        (
            build.number,
            build.timestamp,
            build.duration,
            build.estimated_duration
        ),
        (42, Some(1700000000000), Some(123), Some(456))
    );
    assert_eq!(build.result, None);
    assert_eq!(build.building, Some(true));
    assert_eq!(build.url.as_deref(), Some("https://ci/job/a/42/"));
    assert_eq!(build.description.as_deref(), Some("Building release"));
    assert_eq!(snapshot.last_successful_build.unwrap().number, 40);
    assert_eq!(snapshot.last_failed_build.unwrap().number, 41);
    let request = server.join().unwrap();
    assert!(request.starts_with("GET /jenkins/job/feature%2Fmain/api/json?tree="));
    assert!(!request.to_ascii_lowercase().contains("authorization:"));
    assert!(request.contains("lastBuild%5Bnumber%2C"));
    assert!(request.contains("property%5B_class%5D"));
    assert!(request.contains("buildable"));
    assert!(!request.contains("parameterDefinitions"));
}

#[test]
fn observes_only_the_core_parameter_property_and_optional_buildability() {
    for (fields, parameters, buildable) in [
        (r#"{}"#, false, None),
        (r#"{"property":null,"buildable":null}"#, false, None),
        (
            r#"{"property":{"_class":"hudson.model.ParametersDefinitionProperty"},"buildable":"true"}"#,
            false,
            None,
        ),
        (
            r#"{"property":[null,7,["hudson.model.ParametersDefinitionProperty"],{"_class":false},{"_class":"other.ParametersDefinitionProperty"}],"buildable":true}"#,
            false,
            Some(true),
        ),
        (
            r#"{"property":[{"_class":"unrelated"},{"_class":"hudson.model.ParametersDefinitionProperty","parameterDefinitions":[{"defaultParameterValue":"discarded"}]}],"buildable":false}"#,
            true,
            Some(false),
        ),
    ] {
        let mut payload: serde_json::Value = serde_json::from_str(fields).unwrap();
        payload["name"] = "Example".into();
        payload["color"] = "blue".into();
        payload["lastBuild"] = serde_json::json!({"number": 17});
        let snapshot: JobSnapshot = serde_json::from_value(payload).unwrap();
        assert_eq!(snapshot.has_build_parameters, parameters);
        assert_eq!(snapshot.buildable, buildable);
        assert!(!format!("{snapshot:?}").contains("discarded"));
        assert_eq!(snapshot.last_build.unwrap().number, 17);
    }
}

#[test]
fn reads_parameter_metadata_from_the_wire_and_rejects_truncated_json() {
    for (property, parameters) in [
        (
            r#"[{"_class":"hudson.model.ParametersDefinitionProperty"}]"#,
            true,
        ),
        (
            r#"{"_class":"hudson.model.ParametersDefinitionProperty"}"#,
            false,
        ),
    ] {
        let body =
            format!(r#"{{"name":"job","color":"blue","property":{property},"buildable":true}}"#);
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        let snapshot = client(&url).snapshot(&format!("{url}job/job/")).unwrap();
        assert_eq!(snapshot.has_build_parameters, parameters);
        assert_eq!(snapshot.buildable, Some(true));
        server.join().unwrap();
    }

    for body in [
        r#"{"name":"job","color":"blue","property":[{"_class":"#,
        r#"{"name":"job","color":"blue","buildable":tru"#,
    ] {
        let (url, server) = fixture(response(200, body), Duration::ZERO);
        assert_eq!(
            client(&url).snapshot(&format!("{url}job/job/")),
            Err(ReadError::InvalidPayload)
        );
        server.join().unwrap();
    }
}

#[test]
fn malformed_optional_parameter_metadata_does_not_hide_a_recognized_job() {
    let body = r#"{"name":"job","color":"blue","property":[{"_class":1e1000},{"_class":"hudson.model.ParametersDefinitionProperty","unknown":1e1000}],"buildable":1e1000,"lastBuild":{"number":17}}"#;
    let (url, server) = fixture(response(200, body), Duration::ZERO);
    let snapshot = client(&url).snapshot(&format!("{url}job/job/")).unwrap();
    assert!(snapshot.has_build_parameters);
    assert_eq!(snapshot.buildable, None);
    assert_eq!(snapshot.last_build.unwrap().number, 17);
    server.join().unwrap();
}

#[test]
fn reads_exact_queue_identity_without_changing_health_or_history() {
    for id in [0, 1, 9_007_199_254_740_993, u64::MAX] {
        for stuck in [false, true] {
            let body = format!(
                r#"{{"name":"job","color":"red_anime","queueItem":{{"id":{id},"stuck":{stuck},"inQueueSince":1700000000123}},"lastBuild":{{"number":42}},"lastSuccessfulBuild":{{"number":40}},"lastFailedBuild":{{"number":41}}}}"#
            );
            let (url, server) = fixture(response(200, &body), Duration::ZERO);
            let snapshot = client(&url).snapshot(&format!("{url}job/a/")).unwrap();
            let queue = snapshot.queue_item.as_ref().unwrap();
            assert_eq!(queue.id, Some(id));
            assert_eq!(queue.in_queue_since, Some(1_700_000_000_123));
            assert_eq!(snapshot.status().result, BuildResult::Failed);
            assert!(snapshot.status().building);
            assert_eq!(snapshot.status().stuck, stuck);
            assert_eq!(snapshot.last_build.unwrap().number, 42);
            assert_eq!(snapshot.last_successful_build.unwrap().number, 40);
            assert_eq!(snapshot.last_failed_build.unwrap().number, 41);
            let request = server.join().unwrap();
            assert!(request.starts_with("GET /jenkins/job/a/api/json?tree="));
            assert!(request.contains("queueItem%5Bid%2Cstuck%2Cwhy%2CinQueueSince%5D"));
        }
    }
}

#[test]
fn missing_queue_identity_remains_absent() {
    for queue in [
        "",
        r#", "queueItem":null"#,
        r#", "queueItem":{}"#,
        r#", "queueItem":{"id":null,"stuck":true}"#,
    ] {
        let body = format!(r#"{{"name":"job","color":"blue"{queue}}}"#);
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        let snapshot = client(&url).snapshot(&url).unwrap();
        assert_eq!(snapshot.queue_item.as_ref().and_then(|item| item.id), None);
        assert_eq!(snapshot.status().result, BuildResult::Successful);
        assert!(!snapshot.status().building);
        assert_eq!(snapshot.status().stuck, queue.contains("true"));
        assert_eq!(snapshot.last_build, None);
        server.join().unwrap();
    }
}

#[test]
fn rejects_invalid_queue_identity_with_redacted_payload_error() {
    for id in [
        "-1",
        "1.5",
        "1.0",
        "1e3",
        "18446744073709551616",
        r#""42""#,
        r#""secret-token""#,
        "true",
        "[]",
        "{}",
    ] {
        let body = format!(r#"{{"name":"secret-job","color":"blue","queueItem":{{"id":{id}}}}}"#);
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        let error = client(&url).snapshot(&url).unwrap_err();
        assert_eq!(error, ReadError::InvalidPayload);
        assert!(!format!("{error:?}").contains("secret"));
        server.join().unwrap();
    }
}

#[test]
fn identity_without_stuck_metadata_does_not_fabricate_queue_health() {
    let body = r#"{"name":"job","color":"blue","queueItem":{"id":42,"future":true}}"#;
    let (url, server) = fixture(response(200, body), Duration::ZERO);
    let snapshot = client(&url).snapshot(&url).unwrap();
    assert_eq!(snapshot.queue_item.as_ref().unwrap().id, Some(42));
    assert_eq!(snapshot.status().result, BuildResult::Successful);
    assert!(!snapshot.status().building);
    assert!(!snapshot.status().stuck);
    assert_eq!(snapshot.last_build, None);
    server.join().unwrap();
}

#[test]
fn interprets_every_color_and_queue_state_without_fabricating_history() {
    for (color, expected) in [
        ("blue", BuildResult::Successful),
        ("green", BuildResult::Successful),
        ("yellow", BuildResult::Unstable),
        ("red", BuildResult::Failed),
        ("grey", BuildResult::Indeterminate),
        ("notbuilt", BuildResult::Indeterminate),
        ("disabled", BuildResult::Disabled),
        ("aborted", BuildResult::Aborted),
        ("future", BuildResult::Unknown),
        ("redder", BuildResult::Unknown),
    ] {
        for suffix in ["", "_anime"] {
            for queue in ["null", "{}", "{\"stuck\":false}", "{\"stuck\":true}"] {
                let raw = format!(
                    r#"{{"name":"job","color":"{color}{suffix}","queueItem":{queue},"lastBuild":null}}"#
                );
                let snapshot: JobSnapshot = serde_json::from_str(&raw).unwrap();
                assert_eq!(snapshot.status().result, expected);
                assert_eq!(snapshot.status().building, !suffix.is_empty());
                assert_eq!(snapshot.status().stuck, queue.contains("true"));
                assert_eq!(snapshot.last_build, None);
                assert_eq!(snapshot.last_successful_build, None);
                assert_eq!(snapshot.last_failed_build, None);
            }
        }
    }
    let (url, server) = fixture(
        response(200, r#"{"name":"new","color":"notbuilt"}"#),
        Duration::ZERO,
    );
    assert_eq!(
        client(&url).snapshot(&url).unwrap().status().result,
        BuildResult::Indeterminate
    );
    server.join().unwrap();
}

#[test]
fn validates_configuration_and_resource_boundaries_before_any_connection() {
    for bad in [
        "broken",
        "file:///tmp/job",
        "ftp://ci/",
        "http://user:token@ci/",
        "http://:token@ci/",
        "http://ci/?secret=token",
        "http://ci/#token",
        "http://",
    ] {
        assert!(matches!(
            JenkinsClient::new(bad, None, Duration::from_secs(1)),
            Err(ReadError::InvalidUrl)
        ));
    }
    assert!(matches!(
        JenkinsClient::new("https://ci/", None, Duration::ZERO),
        Err(ReadError::InvalidTimeout)
    ));
    let api = client("http://127.0.0.1:9/jenkins/");
    for bad in [
        "http://127.0.0.1:9/jenkins-other/",
        "http://127.0.0.1:9/outside/",
        "https://127.0.0.1:9/jenkins/",
        "http://127.0.0.1:8/jenkins/",
        "http://127.0.0.1:9/jenkins/../outside/",
        "not-a-url",
        "http://user:token@127.0.0.1:9/jenkins/",
    ] {
        assert_eq!(api.children(bad), Err(ReadError::InvalidUrl));
    }
}

#[test]
fn status_and_payload_failures_are_distinct_and_redacted() {
    for code in [301, 302, 401, 403, 404, 500] {
        let raw = format!(
            "HTTP/1.1 {code} Test\r\nLocation: http://127.0.0.1:9/token\r\nContent-Length: 12\r\nConnection: close\r\n\r\nsecret-token"
        );
        let (url, server) = fixture(raw, Duration::ZERO);
        assert_eq!(client(&url).children(&url), Err(ReadError::Http(code)));
        server.join().unwrap();
    }
    for body in [
        "secret-token",
        "{}",
        r#"{"jobs":null}"#,
        r#"{"jobs":[{"name":12}]}"#,
    ] {
        let (url, server) = fixture(response(200, body), Duration::ZERO);
        let error = client(&url).children(&url).unwrap_err();
        assert_eq!(error, ReadError::InvalidPayload);
        assert!(!format!("{error:?}").contains("secret-token"));
        server.join().unwrap();
    }
    for body in [
        r#"{"name":"job"}"#,
        r#"{"name":"job","color":"blue","lastBuild":{}}"#,
    ] {
        let (url, server) = fixture(response(200, body), Duration::ZERO);
        assert_eq!(client(&url).snapshot(&url), Err(ReadError::InvalidPayload));
        server.join().unwrap();
    }
}

#[test]
fn refuses_oversized_bodies_and_reports_truncated_or_failed_transport() {
    let (url, server) = fixture(
        response(200, &"x".repeat(4 * 1024 * 1024 + 1)),
        Duration::ZERO,
    );
    assert_eq!(client(&url).children(&url), Err(ReadError::BodyTooLarge));
    server.join().unwrap();
    let (url, server) = fixture(
        "HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nx".into(),
        Duration::ZERO,
    );
    assert_eq!(client(&url).children(&url), Err(ReadError::Transport));
    server.join().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    drop(listener);
    assert_eq!(client(&url).children(&url), Err(ReadError::Transport));
    let (url, server) = fixture(response(200, r#"{"jobs":[]}"#), Duration::from_millis(200));
    let api = JenkinsClient::new(&url, None, Duration::from_millis(50)).unwrap();
    assert_eq!(api.children(&url), Err(ReadError::Transport));
    server.join().unwrap();
}

#[test]
fn accepts_a_valid_response_exactly_at_the_size_limit() {
    let mut body = String::from(r#"{"jobs":[]}"#);
    body.push_str(&" ".repeat(4 * 1024 * 1024 - body.len()));
    let (url, server) = fixture(response(200, &body), Duration::ZERO);
    assert!(client(&url).children(&url).unwrap().is_empty());
    server.join().unwrap();
}

#[test]
fn timeout_covers_body_reads_after_successful_headers() {
    let body = r#"{"jobs":[]}"#;
    let headers = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let (url, server) = streamed_fixture(headers, body.into(), Duration::from_millis(200));
    let api = JenkinsClient::new(&url, None, Duration::from_millis(50)).unwrap();
    assert_eq!(api.children(&url), Err(ReadError::Transport));
    server.join().unwrap();
}

#[test]
fn explicit_proxy_routes_reads_and_cannot_follow_redirects() {
    let raw = "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/secret-token\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let (url, server) = fixture(raw.into(), Duration::ZERO);
    let proxy = reqwest::Proxy::all(&url).unwrap();
    let controller = "http://jenkins.invalid/jenkins/";
    let api = JenkinsClient::with_transport(
        controller,
        Some(("user".into(), "secret-token".into())),
        Duration::from_secs(1),
        TransportOptions {
            proxy: ProxyRouting::Explicit(Box::new(proxy)),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(api.children(controller), Err(ReadError::Http(302)));
    let request = server.join().unwrap();
    assert!(request.starts_with("GET http://jenkins.invalid/jenkins/api/json?"));
}

#[test]
fn additional_tls_roots_require_an_https_controller() {
    let root = rcgen::generate_simple_self_signed(vec!["fixture.invalid".into()])
        .unwrap()
        .cert;
    let result = JenkinsClient::with_transport(
        "http://fixture.invalid/jenkins/",
        Some(("fixture".into(), "synthetic-token".into())),
        Duration::from_secs(1),
        TransportOptions {
            roots: vec![reqwest::Certificate::from_der(root.der()).unwrap()],
            ..Default::default()
        },
    );
    assert_eq!(result.err(), Some(ReadError::InvalidUrl));
}

#[test]
fn reads_provenance_in_one_snapshot_and_tolerates_nullable_plugin_actions() {
    let body = r#"{"name":"api","color":"red","lastBuild":{"number":42,"estimatedDuration":-1,"culprits":[null,{"fullName":"Alice"},{}],"actions":[null,{}, {"causes":null},{"causes":[null,{"shortDescription":"Started by Alice","userName":"Alice","future":"ignored"},{"upstreamProject":"Team/API","upstreamBuild":41}]}]},"lastSuccessfulBuild":{"number":40,"culprits":[{"fullName":"Mina"}]},"lastFailedBuild":{"number":41,"culprits":[{"fullName":"Sam"}]}}"#;
    let (url, server) = fixture(response(200, body), Duration::ZERO);
    let snapshot = client(&url).snapshot(&format!("{url}job/api/")).unwrap();
    let build = snapshot.last_build.unwrap();
    assert_eq!(build.estimated_duration, None);
    assert_eq!(
        build.culprits[1].as_ref().unwrap().full_name.as_deref(),
        Some("Alice")
    );
    let causes = &build.actions[3].as_ref().unwrap().causes;
    assert_eq!(
        causes[1].as_ref().unwrap().short_description.as_deref(),
        Some("Started by Alice")
    );
    assert_eq!(causes[2].as_ref().unwrap().upstream_build, Some(41));
    for (history, number, name) in [
        (snapshot.last_successful_build.unwrap(), 40, "Mina"),
        (snapshot.last_failed_build.unwrap(), 41, "Sam"),
    ] {
        assert_eq!(history.number, number);
        assert_eq!(
            history.culprits[0].as_ref().unwrap().full_name.as_deref(),
            Some(name)
        );
    }
    let wire = server.join().unwrap();
    let target = wire.split_whitespace().nth(1).unwrap();
    let request = reqwest::Url::parse(&format!("http://fixture{target}")).unwrap();
    let tree = request.query_pairs().find(|(k, _)| k == "tree").unwrap().1;
    assert!(tree.contains("culprits[fullName]"));
    assert!(
        tree.contains("actions[causes[shortDescription,userName,upstreamProject,upstreamBuild]]")
    );
    for field in ["lastSuccessfulBuild", "lastFailedBuild"] {
        let fields = tree.split_once(&format!("{field}[")).unwrap().1;
        assert!(
            fields
                .split_once(",culprits[fullName]]")
                .is_some_and(|(fields, _)| !fields.contains(']')),
            "{field}: {tree}"
        );
    }
    assert_eq!(tree.matches("culprits[").count(), 3);
}
#[test]
fn optional_metadata_and_estimates_remain_compatible_and_wrong_types_fail() {
    for extras in [
        "",
        ",\"actions\":null,\"culprits\":null",
        ",\"actions\":[],\"culprits\":[]",
    ] {
        let raw = format!(r#"{{"number":1{extras}}}"#);
        let build: rusty_jenkins_tray::jenkins::BuildSummary = serde_json::from_str(&raw).unwrap();
        assert!(build.actions.is_empty());
        assert!(build.culprits.is_empty());
        assert_eq!(build.estimated_duration, None);
    }
    for (raw, expected) in [
        ("null", None),
        ("-1", None),
        ("-9", None),
        ("0", Some(0)),
        ("123", Some(123)),
        ("18446744073709551615", Some(u64::MAX)),
        ("18446744073709551616", None),
    ] {
        let raw = format!(r#"{{"number":1,"estimatedDuration":{raw}}}"#);
        let build: rusty_jenkins_tray::jenkins::BuildSummary = serde_json::from_str(&raw).unwrap();
        assert_eq!(build.estimated_duration, expected);
    }
    for extra in [
        r#""actions":{}"#,
        r#""culprits":[{"fullName":7}]"#,
        r#""actions":[{"causes":42}]"#,
        r#""actions":[{"causes":[{"upstreamBuild":"bad"}]}]"#,
        r#""estimatedDuration":"bad""#,
        r#""estimatedDuration":1.5"#,
    ] {
        let body = format!(r#"{{"name":"api","color":"red","lastBuild":{{"number":1,{extra}}}}}"#);
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        assert_eq!(client(&url).snapshot(&url), Err(ReadError::InvalidPayload));
        server.join().unwrap();
    }
}

#[test]
fn snapshot_display_name_is_requested_and_retained_without_changing_health() {
    let alias = "  Déploiement / API  ";
    let body=serde_json::json!({"name":"raw", "displayName":alias,"color":"red_anime","lastBuild":{"number":9}}).to_string();
    let (url, server) = fixture(response(200, &body), Duration::ZERO);
    let snapshot = client(&url).snapshot(&format!("{url}job/raw/")).unwrap();
    assert_eq!(snapshot.display_name.as_deref(), Some(alias));
    assert_eq!(snapshot.status().result, BuildResult::Failed);
    assert!(snapshot.status().building);
    assert_eq!(snapshot.last_build.unwrap().number, 9);
    assert!(
        server
            .join()
            .unwrap()
            .contains("?tree=name%2CdisplayName%2Ccolor%2C")
    );
}
#[test]
fn optional_display_name_absence_and_invalid_types_have_explicit_semantics() {
    for fragment in ["", ",\"displayName\":null"] {
        let body = format!("{{\"name\":\"raw\",\"color\":\"blue\"{fragment}}}");
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        assert_eq!(client(&url).snapshot(&url).unwrap().display_name, None);
        server.join().unwrap();
    }
    for value in ["42", "true", "[]", "{}"] {
        let body = format!("{{\"name\":\"raw\",\"color\":\"blue\",\"displayName\":{value}}}");
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        assert_eq!(client(&url).snapshot(&url), Err(ReadError::InvalidPayload));
        server.join().unwrap();
    }
}

#[test]
fn malformed_optional_queue_reason_does_not_invalidate_queue_identity() {
    for why in ["null", "42", r#"{"message":"executor busy"}"#] {
        let body = format!(
            r#"{{"name":"job","color":"blue","queueItem":{{"id":73,"stuck":true,"why":{why}}}}}"#
        );
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        let snapshot = client(&url)
            .snapshot(&format!("{url}job/example/"))
            .unwrap();
        assert!(snapshot.status().stuck);
        let queue = snapshot.queue_item.unwrap();
        assert_eq!(queue.id, Some(73));
        assert!(queue.why.is_none());
        server.join().unwrap();
    }
}

#[test]
fn invalid_queue_times_preserve_identity_status_and_reason() {
    for since in [
        "",
        ",\"inQueueSince\":null",
        ",\"inQueueSince\":0",
        ",\"inQueueSince\":-1",
        ",\"inQueueSince\":0.5",
        ",\"inQueueSince\":1e400",
        ",\"inQueueSince\":\"1700000000123\"",
        ",\"inQueueSince\":{}",
    ] {
        let body = format!(
            r#"{{"name":"job","color":"blue","queueItem":{{"id":73,"stuck":true,"why":"busy"{since}}}}}"#
        );
        let (url, server) = fixture(response(200, &body), Duration::ZERO);
        let snapshot = client(&url).snapshot(&url).unwrap();
        assert!(snapshot.status().stuck);
        let queue = snapshot.queue_item.unwrap();
        assert_eq!(queue.id, Some(73));
        assert_eq!(queue.why.as_deref(), Some("busy"));
        assert_eq!(queue.in_queue_since, None);
        server.join().unwrap();
    }

    let malformed = r#"{"name":"job","color":"blue","queueItem":{"inQueueSince":truX}}"#;
    let (url, server) = fixture(response(200, malformed), Duration::ZERO);
    assert_eq!(client(&url).snapshot(&url), Err(ReadError::InvalidPayload));
    server.join().unwrap();
}
