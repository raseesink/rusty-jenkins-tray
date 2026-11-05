use rusty_jenkins_tray::jenkins::{DiscoveryError, JenkinsClient, ReadError};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const FOLDER: &str = "com.cloudbees.hudson.plugins.folder.Folder";
const MULTIBRANCH: &str = "org.jenkinsci.plugins.workflow.multibranch.WorkflowMultiBranchProject";
const ORGANIZATION: &str = "jenkins.branch.OrganizationFolder";

fn entry(name: &str, path: &str, class: Option<&str>, color: Option<&str>) -> Value {
    json!({"name":name,"url":format!("@BASE@{path}"),"_class":class,"color":color})
}

fn step(path: &str, jobs: Vec<Value>) -> (String, u16, Value) {
    (
        format!("/jenkins/{path}api/json"),
        200,
        json!({"jobs":jobs}),
    )
}

// Bounded accept/read deadlines make missing traversal requests fail, not hang.
// @BASE@ is expanded only after binding the ephemeral loopback port.
fn server(steps: Vec<(String, u16, Value)>) -> (String, JoinHandle<()>) {
    server_with_auth(steps, None)
}

fn server_with_auth(
    steps: Vec<(String, u16, Value)>,
    expected_auth: Option<&'static str>,
) -> (String, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}/jenkins/", listener.local_addr().unwrap());
    let fixture_base = base.clone();
    let handle = thread::spawn(move || {
        for (path, status, body) in steps {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline, "missing request for {path}");
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(error) => panic!("{error}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
            }
            let request = String::from_utf8(request).unwrap();
            let authorization = request.lines().find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("authorization")
                    .then_some(value.trim())
            });
            assert_eq!(authorization, expected_auth);
            let target = request.split_whitespace().nth(1).unwrap();
            let parsed = reqwest::Url::parse(&format!("http://fixture{target}")).unwrap();
            assert_eq!(parsed.path(), path);
            assert_eq!(
                parsed
                    .query_pairs()
                    .find(|(key, _)| key == "tree")
                    .unwrap()
                    .1,
                "jobs[name,url,_class,color]"
            );
            let body = body.to_string().replace("@BASE@", &fixture_base);
            write!(
                stream,
                "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    (base, handle)
}

fn client(base: &str) -> JenkinsClient {
    JenkinsClient::new(base, None, Duration::from_secs(2)).unwrap()
}

#[test]
fn discovers_nested_containers_in_depth_first_order_and_preserves_name_components() {
    let (base, fixture) = server(vec![
        step(
            "",
            vec![
                entry("top", "job/top", None, Some("blue")),
                entry("org", "job/org/", Some(ORGANIZATION), Some("blue")),
                entry(
                    "custom",
                    "job/custom/",
                    Some("plugin.CustomContainer"),
                    None,
                ),
                entry(
                    "last",
                    "job/last/",
                    Some("plugin.CustomJob"),
                    Some("future"),
                ),
            ],
        ),
        step(
            "job/org/",
            vec![entry(
                "folder",
                "job/org/job/folder/",
                Some(FOLDER),
                Some("blue"),
            )],
        ),
        step(
            "job/org/job/folder/",
            vec![
                entry("main", "job/org/job/folder/job/main/", None, Some("red")),
                entry("branches", "job/branches/", Some(MULTIBRANCH), Some("blue")),
            ],
        ),
        step(
            "job/branches/",
            vec![entry(
                "feature/main",
                "job/branches/job/feature%2Fmain/",
                Some("org.jenkinsci.plugins.workflow.job.WorkflowJob"),
                Some("yellow_anime"),
            )],
        ),
        step(
            "job/custom/",
            vec![entry(
                "main",
                "job/custom/job/main/",
                None,
                Some("disabled"),
            )],
        ),
    ]);
    let jobs = client(&base).discover(20).unwrap();
    let paths: Vec<_> = jobs.iter().map(|job| job.path.clone()).collect();
    assert_eq!(
        paths,
        vec![
            vec!["top"],
            vec!["org", "folder", "main"],
            vec!["org", "folder", "branches", "feature/main"],
            vec!["custom", "main"],
            vec!["last"]
        ]
    );
    assert_eq!(jobs[0].job.url, format!("{base}job/top/"));
    assert_eq!(jobs[2].job.color.as_deref(), Some("yellow_anime"));
    assert!(jobs[2].job.url.ends_with("feature%2Fmain/"));
    assert_eq!(jobs[4].job.class.as_deref(), Some("plugin.CustomJob"));
    fixture.join().unwrap();
}

#[test]
fn deduplicates_destinations_and_terminates_cycles_without_spending_extra_budget() {
    let (base, fixture) = server(vec![
        step(
            "",
            vec![
                entry("folder", "job/folder/", Some(FOLDER), None),
                entry("alias", "job/shared/", None, Some("blue")),
                entry("folder-alias", "job/folder", Some(FOLDER), None),
            ],
        ),
        step(
            "job/folder/",
            vec![
                entry("first", "job/shared", None, Some("red")),
                entry("controller-cycle", "", Some(FOLDER), None),
                entry("self-cycle", "job/folder/", Some(FOLDER), None),
            ],
        ),
    ]);
    let jobs = client(&base).discover(3).unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].path, vec!["folder", "first"]);
    assert_eq!(jobs[0].job.color.as_deref(), Some("red"));
    fixture.join().unwrap();
}

#[test]
fn empty_controllers_and_folders_succeed_at_the_exact_budget() {
    let (base, fixture) = server(vec![step("", vec![])]);
    assert!(client(&base).discover(1).unwrap().is_empty());
    fixture.join().unwrap();
    let (base, fixture) = server(vec![
        step("", vec![entry("empty", "job/empty/", None, None)]),
        step("job/empty/", vec![]),
    ]);
    assert!(client(&base).discover(2).unwrap().is_empty());
    fixture.join().unwrap();
}

#[test]
fn rejects_zero_and_exhausted_budgets_without_partial_success() {
    assert_eq!(
        client("http://127.0.0.1:9/jenkins/").discover(0),
        Err(DiscoveryError::LimitExceeded)
    );
    for budget in [1, 2, 3] {
        let (base, fixture) = server(vec![step(
            "",
            vec![
                entry("first", "job/first/", None, Some("blue")),
                entry("second", "job/second/", None, Some("red")),
            ],
        )]);
        let outcome = client(&base).discover(budget);
        if budget == 3 {
            assert_eq!(outcome.unwrap().len(), 2);
        } else {
            assert_eq!(outcome, Err(DiscoveryError::LimitExceeded));
        }
        fixture.join().unwrap();
    }
}

#[test]
fn rejects_unsafe_leaf_and_container_destinations_before_following_them() {
    for color in [None, Some("blue")] {
        for unsafe_url in [
            "https://outside.invalid/job/a/",
            "@BASE@../outside/",
            "@BASE@job/a/?token=secret",
            "not-a-url",
        ] {
            let node = json!({"name":"unsafe","url":unsafe_url,"color":color});
            let (base, fixture) = server(vec![step("", vec![node])]);
            assert_eq!(
                client(&base).discover(10),
                Err(DiscoveryError::Read(ReadError::InvalidUrl))
            );
            fixture.join().unwrap();
        }
    }
}

#[test]
fn root_and_later_subtree_failures_cannot_be_mistaken_for_complete_discovery() {
    let (base, fixture) = server(vec![(
        "/jenkins/api/json".into(),
        503,
        json!({"error":"secret"}),
    )]);
    assert_eq!(
        client(&base).discover(10),
        Err(DiscoveryError::Read(ReadError::Http(503)))
    );
    fixture.join().unwrap();
    for (status, body, expected) in [
        (403, json!({"error":"secret"}), ReadError::Http(403)),
        (200, json!({"wrong":[]}), ReadError::InvalidPayload),
    ] {
        let (base, fixture) = server(vec![
            step(
                "",
                vec![
                    entry("good", "job/good/", None, Some("green")),
                    entry("bad", "job/bad/", None, None),
                ],
            ),
            ("/jenkins/job/bad/api/json".into(), status, body),
        ]);
        assert_eq!(
            client(&base).discover(10),
            Err(DiscoveryError::Read(expected))
        );
        fixture.join().unwrap();
    }
}

#[test]
fn walks_deep_hierarchy_without_losing_ancestors() {
    let depth = 96;
    let mut steps = vec![step("", vec![entry("folder-0", "job/f0/", None, None)])];
    for i in 0..depth {
        let children = if i + 1 == depth {
            vec![entry("leaf", "job/leaf/", None, Some("blue"))]
        } else {
            vec![entry(
                &format!("folder-{}", i + 1),
                &format!("job/f{}/", i + 1),
                None,
                None,
            )]
        };
        steps.push(step(&format!("job/f{i}/"), children));
    }
    let (base, fixture) = server(steps);
    let jobs = client(&base).discover(depth + 2).unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].path.len(), depth + 1);
    assert_eq!(jobs[0].path.first().unwrap(), "folder-0");
    assert_eq!(jobs[0].path.last().unwrap(), "leaf");
    fixture.join().unwrap();
}

#[test]
fn recursive_requests_retain_exact_token_authentication() {
    let (base, fixture) = server_with_auth(
        vec![
            step("", vec![entry("folder", "job/folder/", Some(FOLDER), None)]),
            step(
                "job/folder/",
                vec![entry("job", "job/folder/job/job/", None, Some("blue"))],
            ),
        ],
        Some("Basic dXNlcjp0b2tlbg=="),
    );
    let api = JenkinsClient::new(
        &base,
        Some(("user".into(), "token".into())),
        Duration::from_secs(2),
    )
    .unwrap();
    assert_eq!(api.discover(3).unwrap()[0].path, vec!["folder", "job"]);
    fixture.join().unwrap();
}

#[test]
fn exhausted_budget_stops_before_reading_another_container() {
    let (base, fixture) = server(vec![step(
        "",
        vec![entry("folder", "job/folder/", Some(FOLDER), None)],
    )]);
    assert_eq!(
        client(&base).discover(1),
        Err(DiscoveryError::LimitExceeded)
    );
    fixture.join().unwrap();
}

#[test]
fn cancellation_before_after_and_during_traversal_never_returns_partial_success() {
    use std::cell::Cell;
    let client = JenkinsClient::new("http://127.0.0.1:1/", None, Duration::from_secs(1)).unwrap();
    assert_eq!(
        client.discover_until(10, &|| true),
        Err(DiscoveryError::Cancelled)
    );
    for jobs in [
        vec![],
        vec![entry("folder", "job/folder/", Some(FOLDER), None)],
    ] {
        let (base, handle) = server(vec![step("", jobs)]);
        let calls = Cell::new(0);
        let client = JenkinsClient::new(&base, None, Duration::from_secs(1)).unwrap();
        assert_eq!(
            client.discover_until(10, &|| {
                let before = calls.get();
                calls.set(before + 1);
                before >= 1
            }),
            Err(DiscoveryError::Cancelled)
        );
        handle.join().unwrap();
    }
}
