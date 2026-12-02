//! Shared filtering and canonical controller/job order for the monitor.
use super::names;
use crate::{
    BuildResult, BuildStatus,
    config::{Configuration, ServerSettings},
    polling::{JobKey, JobView, PollReport},
};

pub(super) type Job<'a> = (&'a JobKey, &'a JobView);

pub(super) struct Group<'a> {
    pub controller: &'a str,
    pub settings: &'a ServerSettings,
    pub jobs: Vec<Job<'a>>,
}

pub(super) struct Matches<'a> {
    pub groups: Vec<Group<'a>>,
    pub count: usize,
    pub current: bool,
    pub searching: bool,
    pub observations: bool,
    pub waiting: bool,
    problems_only: bool,
}

impl<'a> Matches<'a> {
    pub fn new(
        configuration: &'a Configuration,
        report: Option<&'a PollReport>,
        worker_failed: bool,
        search: &str,
        problems_only: bool,
    ) -> Self {
        let query = search.to_lowercase();
        let observations = report.is_some_and(|report| !report.jobs.is_empty());
        let waiting = !observations
            && configuration
                .servers()
                .values()
                .any(|server| !server.selected.is_empty());
        let mut result = Self {
            groups: Vec::new(),
            count: 0,
            current: !worker_failed && report.is_some_and(|report| !report.cancelled),
            searching: !query.is_empty(),
            observations,
            waiting,
            problems_only,
        };
        let Some(report) = report else {
            return result;
        };
        let mut jobs = report.jobs.iter().peekable();
        for (controller, settings) in configuration.servers() {
            while jobs
                .peek()
                .is_some_and(|(key, _)| key.controller < *controller)
            {
                jobs.next();
            }
            let mut matching = Vec::new();
            while jobs
                .peek()
                .is_some_and(|(key, _)| key.controller == *controller)
            {
                let (key, view) = jobs.next().expect("peeked matching controller");
                if (!result.problems_only || {
                    let status = row_status(view, result.current);
                    status.result >= BuildResult::Indeterminate || status.stuck
                }) && (!result.searching
                    || names::matches(view, configuration.show_project_display_names(), &query))
                {
                    matching.push((key, view));
                }
            }
            if !matching.is_empty() {
                result.count += matching.len();
                result.groups.push(Group {
                    controller,
                    settings,
                    jobs: matching,
                });
            }
        }
        result
    }

    pub fn filtered(&self) -> bool {
        self.searching || self.problems_only
    }

    pub fn count_label(&self) -> String {
        match self.count {
            1 => "1 matching job".into(),
            count => format!("{count} matching jobs"),
        }
    }
}

pub(super) fn row_status(view: &JobView, current: bool) -> BuildStatus {
    let mut status = view.status();
    status.stuck &= current;
    status
}

/// Replace offscreen cards with their measured heights or an estimate until visited.
#[derive(Default)]
pub(super) struct CardHeights {
    layout: Option<CardLayout>,
    measured: std::collections::BTreeMap<JobKey, f32>,
}

#[derive(PartialEq)]
struct CardLayout {
    width: f32,
    compact: bool,
    friendly_names: bool,
    order: super::order::JobOrder,
}

impl CardHeights {
    // At small counts the regular card list fits cheaply, including its offscreen controls.
    pub const VIRTUALIZE_AT: usize = 50;

    pub fn prepare(
        &mut self,
        ui: &eframe::egui::Ui,
        compact: bool,
        friendly_names: bool,
        order: super::order::JobOrder,
    ) {
        let layout = CardLayout {
            width: ui.available_width(),
            compact,
            friendly_names,
            order: if compact {
                order
            } else {
                super::order::JobOrder::Default
            },
        };
        if self.layout.as_ref() != Some(&layout) {
            self.measured.clear();
            self.layout = Some(layout);
        }
    }

    pub fn skip_offscreen(&self, ui: &mut eframe::egui::Ui, key: &JobKey, compact: bool) -> bool {
        use eframe::egui::{Rect, vec2};

        let estimate = if compact { 43.0 } else { 190.0 };
        let height = self.measured.get(key).copied().unwrap_or(estimate);
        let rect = Rect::from_min_size(
            ui.next_widget_position(),
            vec2(ui.available_width(), height),
        );
        let clip = ui.clip_rect();
        // Keep nearby controls available for keyboard focus and prepare the next rows as the user scrolls.
        if clip
            .expand2(vec2(0.0, clip.height() * 0.75))
            .intersects(rect)
        {
            return false;
        }
        ui.advance_cursor_after_rect(rect);
        true
    }

    pub fn record(&mut self, key: &JobKey, height: f32) {
        if let Some(measured) = self.measured.get_mut(key) {
            *measured = height;
        } else {
            self.measured.insert(key.clone(), height);
        }
    }

    pub fn retain_jobs(&mut self, report: &PollReport) {
        self.measured.retain(|key, _| report.jobs.contains_key(key));
    }
}
