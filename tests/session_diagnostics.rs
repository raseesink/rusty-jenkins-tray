use rusty_jenkins_tray::diagnostics::{Event, Journal, metadata};

#[test]
fn report_has_fixed_metadata_counts_and_each_event_without_free_text() {
    let mut journal = Journal::default();
    journal.record(Event::RefreshRequested);
    journal.record(Event::CancelRequested);
    journal.record(Event::Report {
        jobs: 7,
        errors: 2,
        cancelled: true,
    });
    journal.record(Event::Report {
        jobs: 0,
        errors: 0,
        cancelled: false,
    });
    journal.record(Event::WorkerFailed);
    journal.record(Event::TrayFailed);
    journal.record(Event::QuitRequested);
    let report = journal.report(3, 7);
    assert!(metadata().contains(concat!("Version: ", env!("CARGO_PKG_VERSION"))));
    assert!(metadata().contains("License: MIT"));
    assert!(metadata().contains(std::env::consts::OS));
    assert!(metadata().contains(std::env::consts::ARCH));
    assert!(report.starts_with(&metadata()));
    assert!(report.contains("Servers: 3\nSelected jobs: 7"));
    assert!(report.ends_with(concat!(
        "session started\nrefresh requested\ncancel requested\n",
        "report: jobs=7 errors=2 cancelled=true\n",
        "report: jobs=0 errors=0 cancelled=false\n",
        "worker failed\ntray failed\nquit requested\n"
    )));
}

#[test]
fn retains_only_latest_64_events_in_order_and_new_session_is_empty_of_prior_events() {
    let mut journal = Journal::default();
    for jobs in 0..100 {
        journal.record(Event::Report {
            jobs,
            errors: 0,
            cancelled: false,
        });
    }
    let report = journal.report(0, 0);
    let lines: Vec<_> = report
        .lines()
        .filter(|line| line.starts_with("report:"))
        .collect();
    assert_eq!(lines.len(), 64);
    assert_eq!(lines[0], "report: jobs=36 errors=0 cancelled=false");
    assert_eq!(lines[63], "report: jobs=99 errors=0 cancelled=false");
    assert!(!report.contains("session started"));
    let fresh = Journal::default().report(0, 0);
    assert!(fresh.contains("session started"));
    assert!(!fresh.contains("report:"));
}
