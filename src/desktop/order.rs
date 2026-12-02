//! Session-local presentation order for already observed Jenkins builds.
use crate::polling::{JobKey, JobView};
use eframe::egui;
use std::cmp::Reverse;

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) enum JobOrder {
    #[default]
    Default,
    Build,
    Success,
    Failure,
}

impl JobOrder {
    fn label(self) -> &'static str {
        match self {
            Self::Default => "Default order",
            Self::Build => "Latest build",
            Self::Success => "Latest success",
            Self::Failure => "Latest failure",
        }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_label("Sort jobs")
            .selected_text(self.label())
            .width(135.0)
            .show_ui(ui, |ui| {
                for choice in [Self::Default, Self::Build, Self::Success, Self::Failure] {
                    ui.selectable_value(self, choice, choice.label());
                }
            });
    }

    pub(super) fn sort(self, jobs: &mut [(&JobKey, &JobView)]) {
        let Some(date) = self.date() else {
            return;
        };
        jobs.sort_by_cached_key(|(_, view)| Reverse(date.observed(view)));
    }

    pub(super) fn date_label(self, view: &JobView) -> Option<String> {
        let field = self.date()?;
        let label = match field {
            BuildDate::Build => "Last build time",
            _ => field.label(),
        };
        let date = super::details::format_timestamp(field.timestamp(view));
        Some(format!("{label} · {date}"))
    }

    fn date(self) -> Option<BuildDate> {
        Some(match self {
            Self::Default => return None,
            Self::Build => BuildDate::Build,
            Self::Success => BuildDate::Success,
            Self::Failure => BuildDate::Failure,
        })
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum BuildDate {
    Build,
    Success,
    Failure,
}

impl BuildDate {
    pub const COLUMNS: [Self; 3] = [Self::Build, Self::Success, Self::Failure];

    pub fn label(self) -> &'static str {
        match self {
            Self::Build => "Last build",
            Self::Success => "Last success",
            Self::Failure => "Last failure",
        }
    }

    fn timestamp(self, view: &JobView) -> Option<u64> {
        let snapshot = view.snapshot.as_ref()?;
        let build = match self {
            Self::Build => snapshot.last_build.as_ref(),
            Self::Success => snapshot.last_successful_build.as_ref(),
            Self::Failure => snapshot.last_failed_build.as_ref(),
        }?;
        build.timestamp
    }

    pub fn observed(self, view: &JobView) -> Option<time::UtcDateTime> {
        self.timestamp(view).and_then(super::details::observed_time)
    }
}
