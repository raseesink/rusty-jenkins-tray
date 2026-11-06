//! Memory-only support observations. Deliberately cannot accept arbitrary text.

use std::collections::VecDeque;

pub mod startup;

const LIMIT: usize = 64;

#[derive(Clone, Copy)]
pub enum Event {
    Started,
    RefreshRequested,
    CancelRequested,
    Report {
        jobs: usize,
        errors: usize,
        cancelled: bool,
    },
    WorkerFailed,
    TrayFailed,
    QuitRequested,
}

pub struct Journal {
    events: VecDeque<Event>,
}
impl Default for Journal {
    fn default() -> Self {
        let mut journal = Self {
            events: VecDeque::new(),
        };
        journal.record(Event::Started);
        journal
    }
}
impl Journal {
    pub fn record(&mut self, event: Event) {
        if self.events.len() == LIMIT {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
    pub fn report(&self, servers: usize, selected: usize) -> String {
        let mut report = format!(
            "{}\nServers: {servers}\nSelected jobs: {selected}\n\nRecent session events (oldest first; maximum 64):\n",
            metadata()
        );
        for event in &self.events {
            let line = match event {
                Event::Started => "session started".into(),
                Event::RefreshRequested => "refresh requested".into(),
                Event::CancelRequested => "cancel requested".into(),
                Event::Report {
                    jobs,
                    errors,
                    cancelled,
                } => format!("report: jobs={jobs} errors={errors} cancelled={cancelled}"),
                Event::WorkerFailed => "worker failed".into(),
                Event::TrayFailed => "tray failed".into(),
                Event::QuitRequested => "quit requested".into(),
            };
            report.push_str(&line);
            report.push('\n');
        }
        report
    }
}

pub fn metadata() -> String {
    format!(
        "Rusty Jenkins Tray\nVersion: {}\nLicense: {}\nPlatform: {} / {}\n",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_LICENSE"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}
