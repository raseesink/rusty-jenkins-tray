use rusty_jenkins_tray::{BuildResult, BuildStatus, aggregate};

const RESULTS: [BuildResult; 7] = [
    BuildResult::Unknown,
    BuildResult::Disabled,
    BuildResult::Aborted,
    BuildResult::Successful,
    BuildResult::Indeterminate,
    BuildResult::Unstable,
    BuildResult::Failed,
];

fn status(result: BuildResult, building: bool, stuck: bool) -> BuildStatus {
    BuildStatus {
        result,
        building,
        stuck,
    }
}

#[test]
fn parses_jenkins_results_case_insensitively() {
    for (raw, expected) in [
        ("SUCCESS", BuildResult::Successful),
        ("FAILURE", BuildResult::Failed),
        ("UNSTABLE", BuildResult::Unstable),
        ("ABORTED", BuildResult::Aborted),
        ("NOT_BUILT", BuildResult::Indeterminate),
    ] {
        for input in [raw.to_owned(), raw.to_ascii_lowercase()] {
            assert_eq!(BuildResult::from_jenkins(Some(&input)), expected);
        }
    }
    assert_eq!(
        BuildResult::from_jenkins(Some("sUcCeSs")),
        BuildResult::Successful
    );
}

#[test]
fn absent_and_unrecognized_results_are_unknown() {
    for raw in [
        None,
        Some(""),
        Some("future"),
        Some(" SUCCESS "),
        Some("DISABLED"),
        Some("成功"),
    ] {
        assert_eq!(BuildResult::from_jenkins(raw), BuildResult::Unknown);
    }
}

#[test]
fn empty_monitor_has_no_result_or_activity() {
    assert_eq!(aggregate([]), status(BuildResult::Unknown, false, false));
}

#[test]
fn every_single_status_is_preserved() {
    for result in RESULTS {
        for building in [false, true] {
            for stuck in [false, true] {
                let input = status(result, building, stuck);
                assert_eq!(aggregate([input]), input);
            }
        }
    }
}

#[test]
fn every_pair_uses_original_severity_order_and_independent_activity() {
    for (left_rank, left) in RESULTS.into_iter().enumerate() {
        for (right_rank, right) in RESULTS.into_iter().enumerate() {
            let expected = if left_rank >= right_rank { left } else { right };
            for left_building in [false, true] {
                for right_building in [false, true] {
                    for left_stuck in [false, true] {
                        for right_stuck in [false, true] {
                            let a = status(left, left_building, left_stuck);
                            let b = status(right, right_building, right_stuck);
                            let output = status(
                                expected,
                                left_building || right_building,
                                left_stuck || right_stuck,
                            );
                            assert_eq!(aggregate([a, b]), output);
                            assert_eq!(aggregate([b, a]), output);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn multiple_servers_preserve_flags_from_jobs_other_than_the_worst() {
    let jobs = [
        status(BuildResult::Successful, true, false),
        status(BuildResult::Failed, false, false),
        status(BuildResult::Unstable, false, true),
        status(BuildResult::Indeterminate, false, false),
    ];
    let expected = status(BuildResult::Failed, true, true);
    for offset in 0..jobs.len() {
        assert_eq!(
            aggregate(jobs.into_iter().cycle().skip(offset).take(jobs.len())),
            expected
        );
    }
    assert_eq!(aggregate(jobs.into_iter().rev()), expected);
}
