use rusty_jenkins_tray::{
    desktop::navigation::{Destinations, parameter_form_url},
    jenkins::ReadError,
    polling::{JobKey, JobView},
};

fn key(resource: &str) -> JobKey {
    JobKey {
        controller: "https://ci.example/jenkins/".into(),
        relative_url: resource.into(),
    }
}
fn view(color: &str, build: Option<u64>) -> JobView {
    JobView {
        path: vec!["API".into()],
        snapshot: Some(serde_json::from_value(serde_json::json!({
            "name":"API", "color":color,
            "lastBuild":build.map(|n| serde_json::json!({"number":n,"url":"https://evil.example/"}))
        })).unwrap()),
        last_success: None,
        error: Some(rusty_jenkins_tray::polling::PollError::Read(ReadError::Transport)),
    }
}
#[test]
fn preserves_context_encoding_and_observed_console_without_trusting_payload_url() {
    let d = Destinations::for_job(
        &key("job/Team/job/feature%252Fone/"),
        &view("red", Some(42)),
    )
    .unwrap();
    assert_eq!(
        d.project,
        "https://ci.example/jenkins/job/Team/job/feature%252Fone/"
    );
    assert_eq!(
        d.console.as_deref(),
        Some("https://ci.example/jenkins/job/Team/job/feature%252Fone/42/console")
    );
    assert_eq!(d.default, d.console.unwrap());
}
#[test]
fn contextual_navigation_uses_raw_status_and_requires_known_build() {
    for (color, console) in [
        ("blue", false),
        ("yellow", true),
        ("red", true),
        ("blue_anime", true),
        ("grey", false),
        ("aborted", false),
    ] {
        for build in [None, Some(0), Some(99)] {
            let d = Destinations::for_job(&key("job/api/"), &view(color, build)).unwrap();
            assert_eq!(
                d.default,
                if console && build.is_some() {
                    d.console.clone().unwrap()
                } else {
                    d.project
                }
            );
            assert_eq!(d.console.is_some(), build.is_some());
        }
    }
    let mut v = view("red", Some(1));
    v.snapshot = None;
    let d = Destinations::for_job(&key("job/api"), &v).unwrap();
    assert_eq!(d.project, "https://ci.example/jenkins/job/api/");
    assert!(d.console.is_none());
    assert_eq!(d.default, d.project);
}
#[test]
fn rejects_unsafe_references_and_controllers() {
    for resource in [
        "",
        "/job/api/",
        "//evil.example/job/",
        "https://evil.example/job/",
        "../job/api/",
        "job/../api/",
        "job/%2e%2e/api/",
        "job/%2E/api/",
        "job/folder%2f..%2Fapi/",
        "job/%2e%2e%2fapi/",
        "job/api/?token=secret",
        "job/api/#fragment",
        "job\\api/",
        "job/%5capi/",
        "job/api/\n",
    ] {
        assert!(
            Destinations::for_job(&key(resource), &view("red", Some(42))).is_none(),
            "{resource:?}"
        );
    }
    for controller in [
        "invalid",
        "file:///tmp/",
        "https://user:secret@ci.example/",
        "https://ci.example/?token=secret",
    ] {
        let mut k = key("job/api/");
        k.controller = controller.into();
        assert!(Destinations::for_job(&k, &view("blue", None)).is_none());
    }
}

#[test]
fn encoded_branch_separator_is_preserved_when_it_is_not_traversal() {
    let d = Destinations::for_job(&key("job/feature%2Fmain/"), &view("blue", None)).unwrap();
    assert_eq!(d.project, "https://ci.example/jenkins/job/feature%2Fmain/");
}

#[test]
fn parameter_form_requires_a_positive_observation_and_validated_job_identity() {
    let job = key("job/folder/job/release%2Fmain");
    let mut observation = view("blue", None);
    observation.error = None;
    assert!(parameter_form_url(&job, &observation).is_none());
    observation.snapshot.as_mut().unwrap().has_build_parameters = true;
    assert_eq!(
        parameter_form_url(&job, &observation).as_deref(),
        Some("https://ci.example/jenkins/job/folder/job/release%2Fmain/build")
    );
    assert!(parameter_form_url(&key("https://unrelated.example/job/"), &observation).is_none());
    observation.snapshot = None;
    assert!(parameter_form_url(&job, &observation).is_none());
}
