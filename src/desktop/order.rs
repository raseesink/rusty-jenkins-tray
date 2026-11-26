//! Session-local presentation order for already observed Jenkins builds.
use crate::{
    jenkins::{BuildSummary, JobSnapshot},
    polling::{JobKey, JobView},
};
use eframe::egui;
use std::cmp::Reverse;

type BuildField = fn(&JobSnapshot) -> Option<&BuildSummary>;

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
        let Some((_, select)) = self.field() else {
            return;
        };
        jobs.sort_by_cached_key(|(_, view)| {
            Reverse(timestamp(view, select).and_then(super::details::observed_time))
        });
    }

    pub(super) fn date_label(self, view: &JobView) -> Option<String> {
        let (label, select) = self.field()?;
        let date = super::details::format_timestamp(timestamp(view, select));
        Some(format!("{label} · {date}"))
    }

    fn field(self) -> Option<(&'static str, BuildField)> {
        Some(match self {
            Self::Default => return None,
            Self::Build => ("Last build time", |snapshot| snapshot.last_build.as_ref()),
            Self::Success => ("Last success", |snapshot| {
                snapshot.last_successful_build.as_ref()
            }),
            Self::Failure => ("Last failure", |snapshot| {
                snapshot.last_failed_build.as_ref()
            }),
        })
    }
}

fn timestamp(view: &JobView, select: BuildField) -> Option<u64> {
    view.snapshot
        .as_ref()
        .and_then(select)
        .and_then(|build| build.timestamp)
}
