use rusty_jenkins_tray::{
    desktop::details::{JobDetails, format_duration, format_timestamp, history_culprits},
    jenkins::ReadError,
    polling::{JobView, PollError},
};
fn view(value: serde_json::Value) -> JobView {
    JobView {
        path: vec!["API".into()],
        snapshot: Some(serde_json::from_value(value).unwrap()),
        last_success: None,
        error: None,
    }
}
#[test]
fn utc_and_duration_formatting_are_checked_and_deterministic() {
    assert_eq!(format_timestamp(None), "Not available");
    assert_eq!(format_timestamp(Some(0)), "1970-01-01 00:00:00 UTC");
    assert_eq!(
        format_timestamp(Some(1700000000123)),
        "2023-11-14 22:13:20 UTC"
    );
    assert_eq!(format_timestamp(Some(u64::MAX)), "Not available");
    for (ms, expected) in [
        (0, "0 ms"),
        (999, "999 ms"),
        (1000, "1 s"),
        (59999, "59 s"),
        (60000, "1 m 0 s"),
        (3600000, "1 h 0 m 0 s"),
        (183845000, "2 d 3 h 4 m 5 s"),
        (u64::MAX, "213503982334 d 14 h 25 m 51 s"),
    ] {
        assert_eq!(format_duration(Some(ms)), expected);
    }
    assert_eq!(format_duration(None), "Not available");
}
#[test]
fn presents_history_and_provenance_without_blame_or_markup_execution() {
    let v = view(
        serde_json::json!({"name":"API","color":"red","lastBuild":{"number":42,"result":"FAILURE","timestamp":1700000000000_u64,"duration":65000,"estimatedDuration":120000,"description":"<b>Release candidate</b>","actions":[null,{}, {"causes":[{"shortDescription":"Started by Alice","userName":"ignored"},{"userName":"Bob"},{"upstreamProject":"Team/Build","upstreamBuild":41},{"upstreamProject":"Nightly"},{}, {"shortDescription":"Started by Alice"}]}],"culprits":[{"fullName":"Alice"},null,{"fullName":"Alice"},{"fullName":"Bob"},{}]},"lastSuccessfulBuild":{"number":40,"timestamp":0},"lastFailedBuild":{"number":42}}),
    );
    let details = JobDetails::from_view(&v);
    assert_eq!(
        details.history,
        [
            "Last success · #40 · 1970-01-01 00:00:00 UTC",
            "Last failure · #42 · Not available"
        ]
    );
    assert_eq!(history_culprits(&v).count(), 0);
    for line in [
        "Build #42",
        "Result · FAILURE",
        "Scheduled · 2023-11-14 22:13:20 UTC",
        "Duration · 1 m 5 s",
        "Estimate · 2 m 0 s",
        "Description · <b>Release candidate</b>",
        "Cause · Started by Alice",
        "Cause · Started by Bob",
        "Cause · Upstream: Team/Build #41",
        "Cause · Upstream: Nightly",
        "Jenkins culprit · Alice",
        "Jenkins culprit · Bob",
    ] {
        assert!(
            details.lines.iter().any(|s| s == line),
            "{line}: {:?}",
            details.lines
        );
    }
    assert_eq!(
        details
            .lines
            .iter()
            .filter(|s| s.as_str() == "Cause · Started by Alice")
            .count(),
        1
    );
}
#[test]
fn running_stale_and_missing_metadata_remain_explicit() {
    let mut v = view(
        serde_json::json!({"name":"API","color":"red_anime","lastBuild":{"number":1,"duration":0,"estimatedDuration":0,"description":" \n\t ","actions":[{"causes":[{"shortDescription":" ","userName":" "}]}],"culprits":[{"fullName":" "}]}}),
    );
    v.error = Some(PollError::Read(ReadError::Transport));
    let details = JobDetails::from_view(&v);
    for line in [
        "Saved snapshot · the latest refresh failed.",
        "Result · Running",
        "Duration · 0 ms",
        "Estimate · Not available",
        "Description · Not available",
        "Cause · Not available",
        "Jenkins culprit · Not available",
    ] {
        assert!(details.lines.contains(&line.to_owned()), "{line}");
    }
    let s = v.snapshot.as_mut().unwrap();
    s.last_build.as_mut().unwrap().building = Some(false);
    assert!(
        JobDetails::from_view(&v)
            .lines
            .contains(&"Result · Unknown".into())
    );
    v.snapshot.as_mut().unwrap().last_build = None;
    assert!(
        JobDetails::from_view(&v)
            .lines
            .contains(&"No build details available.".into())
    );
    v.snapshot = None;
    assert_eq!(history_culprits(&v).count(), 0);
    assert_eq!(
        JobDetails::from_view(&v).lines,
        vec!["No build details available."]
    );
}
#[test]
fn bounds_description_and_distinct_provenance_with_unicode_safe_omissions() {
    let causes: Vec<_> = (0..15)
        .map(|n| serde_json::json!({"shortDescription":format!("Cause {n} {}","🔧".repeat(400))}))
        .collect();
    let people: Vec<_> = (0..15)
        .map(|n| serde_json::json!({"fullName":format!("User {n} {}","🔧".repeat(400))}))
        .collect();
    let v = view(
        serde_json::json!({"name":"API","color":"blue","lastBuild":{"number":1,"description":format!("<b>\0\n{}","🔧".repeat(2200)),"actions":[{"causes":causes}],"culprits":people}}),
    );
    let d = JobDetails::from_view(&v);
    let desc = d
        .lines
        .iter()
        .find(|s| s.starts_with("Description · "))
        .unwrap()
        .strip_prefix("Description · ")
        .unwrap();
    assert_eq!(desc.chars().count(), 2000);
    assert!(desc.ends_with('…'));
    assert!(!desc.chars().any(char::is_control));
    for prefix in ["Cause · ", "Jenkins culprit · "] {
        let list: Vec<_> = d
            .lines
            .iter()
            .filter_map(|s| s.strip_prefix(prefix))
            .collect();
        assert_eq!(list.len(), 10);
        assert!(list.iter().all(|s| s.chars().count() <= 256));
    }
    assert!(
        d.lines
            .contains(&"More causes available in Jenkins.".into())
    );
    assert!(
        d.lines
            .contains(&"More culprits available in Jenkins.".into())
    );
}

#[test]
fn history_names_are_independent_and_bounded_even_without_a_latest_build() {
    let name = format!("<b>\n{}", "é".repeat(300));
    let mut names = vec![
        serde_json::json!(null),
        serde_json::json!({"fullName": " \t "}),
        serde_json::json!({"fullName": " \t ".repeat(257)}),
        serde_json::json!({"fullName": "\0".repeat(257)}),
        serde_json::json!({"fullName": &name}),
        serde_json::json!({"fullName": &name}),
    ];
    names.extend((0..12).map(|number| serde_json::json!({"fullName": format!("Name {number}")})));
    let v = view(serde_json::json!({
        "name": "API", "color": "red",
        "lastSuccessfulBuild": {"number": 40, "timestamp": 0, "culprits": null},
        "lastFailedBuild": {"number": 42, "culprits": names}
    }));
    let details = JobDetails::from_view(&v);
    assert_eq!(details.lines, ["No build details available."]);
    assert_eq!(
        details.history[0],
        "Last success · #40 · 1970-01-01 00:00:00 UTC"
    );
    let mut history = history_culprits(&v);
    let failure = history.next().unwrap();
    assert!(history.next().is_none());
    assert_eq!(failure.title, "Last failure #42 · Jenkins culprits");
    assert_eq!(failure.lines.len(), 11);
    let bounded = failure.lines[0].strip_prefix("Jenkins culprit · ").unwrap();
    assert_eq!(bounded.chars().count(), 256);
    assert!(bounded.starts_with("<b> é"));
    assert!(bounded.ends_with('…'));
    assert_eq!(failure.lines[1], "Jenkins culprit · Name 0");
    assert_eq!(failure.lines[9], "Jenkins culprit · Name 8");
    assert_eq!(failure.lines[10], "More culprits available in Jenkins.");
}

#[test]
fn exported_timestamp_is_labelled_scheduled_not_execution_start() {
    let v = view(
        serde_json::json!({"name":"API","color":"blue","lastBuild":{"number":1,"timestamp":0,"startTimeInMillis":3600000}}),
    );
    let details = JobDetails::from_view(&v);
    assert!(
        details
            .lines
            .contains(&"Scheduled · 1970-01-01 00:00:00 UTC".into())
    );
    assert!(!details.lines.iter().any(|s| s.starts_with("Started ·")));
}
#[test]
fn long_upstream_cause_keeps_its_observed_build_number() {
    let v = view(
        serde_json::json!({"name":"API","color":"blue","lastBuild":{"number":1,"actions":[{"causes":[{"upstreamProject":"🔧".repeat(400),"upstreamBuild":u64::MAX}]}]}}),
    );
    let details = JobDetails::from_view(&v);
    let cause = details
        .lines
        .iter()
        .find_map(|s| s.strip_prefix("Cause · "))
        .unwrap();
    assert!(cause.ends_with(" #18446744073709551615"));
    assert!(cause.contains('…'));
    assert!(cause.chars().count() <= 256);
}
