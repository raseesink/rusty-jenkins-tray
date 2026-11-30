//! Session notification/acknowledgement policy. Call only with reports accepted
//! for the current worker selection revision; native delivery belongs to the UI.

use crate::{
    BuildResult, BuildStatus, aggregate,
    polling::{JobKey, JobView, PollReport},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Started,
    Successful,
    Regressed,
    Fixed,
    Improved,
    StillFailing,
    StillUnstable,
    Aborted,
}

impl NotificationKind {
    pub const ALL: [Self; 8] = [
        Self::Started,
        Self::Successful,
        Self::Regressed,
        Self::Fixed,
        Self::Improved,
        Self::StillFailing,
        Self::StillUnstable,
        Self::Aborted,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Started => "Build started",
            Self::Successful => "Build succeeded",
            Self::Regressed => "Build regressed",
            Self::Fixed => "Build fixed",
            Self::Improved => "Build improved",
            Self::StillFailing => "Build still failing",
            Self::StillUnstable => "Build still unstable",
            Self::Aborted => "Build aborted",
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Notification {
    pub key: JobKey,
    pub path: Vec<String>,
    pub build_number: u64,
    pub result: BuildResult,
    pub kind: NotificationKind,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotificationSettings {
    pub enabled: bool,
    pub muted: BTreeSet<NotificationKind>,
    #[serde(default)]
    pub treat_unstable_as_failed: bool,
}
impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            muted: BTreeSet::new(),
            treat_unstable_as_failed: false,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Completed {
    number: u64,
    result: BuildResult,
}
#[derive(Clone, Copy)]
struct Observed {
    build: Completed,
    running: bool,
}
fn observed(view: &JobView) -> Option<Observed> {
    if view.error.is_some() {
        return None;
    }
    let snapshot = view.snapshot.as_ref()?;
    let build = snapshot.last_build.as_ref()?;
    Some(Observed {
        build: Completed {
            number: build.number,
            result: BuildResult::from_jenkins(build.result.as_deref()),
        },
        running: build.building.unwrap_or_else(|| snapshot.status().building),
    })
}
fn eligible(view: &JobView) -> Option<Completed> {
    let current = observed(view)?;
    (!current.running
        && matches!(
            current.build.result,
            BuildResult::Failed | BuildResult::Unstable | BuildResult::Aborted
        )
        && current.build.result == view.status().result)
        .then_some(current.build)
}
fn completion_kind(
    previous: Option<Completed>,
    current: BuildResult,
    treat_unstable_as_failed: bool,
) -> Option<NotificationKind> {
    use BuildResult as R;
    use NotificationKind as K;
    let classify = |result| {
        if treat_unstable_as_failed && result == R::Unstable {
            R::Failed
        } else {
            result
        }
    };
    let previous = previous.map(|build| classify(build.result));
    match (previous, classify(current)) {
        (Some(R::Failed), R::Failed) => Some(K::StillFailing),
        (Some(R::Failed), R::Unstable) => Some(K::Improved),
        (Some(R::Unstable), R::Unstable) => Some(K::StillUnstable),
        (Some(R::Failed | R::Unstable), R::Successful) => Some(K::Fixed),
        (_, R::Failed | R::Unstable) => Some(K::Regressed),
        (_, R::Successful) => Some(K::Successful),
        (_, R::Aborted) => Some(K::Aborted),
        _ => None,
    }
}

#[derive(Default)]
struct History {
    highest: Option<u64>,
    completed: Option<Completed>,
}
impl History {
    fn seed(current: Option<Observed>) -> Self {
        let mut history = Self::default();
        history.advance(current, false);
        history
    }
    fn advance(
        &mut self,
        current: Option<Observed>,
        treat_unstable_as_failed: bool,
    ) -> Option<NotificationKind> {
        let current = current?;
        let number = current.build.number;
        if self.highest.is_some_and(|highest| number < highest) {
            return None;
        }
        let new_number = self.highest != Some(number);
        self.highest = Some(number);
        if current.running {
            return new_number.then_some(NotificationKind::Started);
        }
        if self.completed.is_some_and(|build| number <= build.number) {
            return None;
        }
        let kind = completion_kind(
            self.completed,
            current.build.result,
            treat_unstable_as_failed,
        )?;
        self.completed = Some(current.build);
        Some(kind)
    }
}

#[derive(Default)]
pub struct NotificationState {
    views: BTreeMap<JobKey, JobView>,
    history: BTreeMap<JobKey, History>,
    build_acknowledgements: BTreeMap<JobKey, Completed>,
    project_acknowledgements: BTreeSet<JobKey>,
    cancelled: bool,
}
impl NotificationState {
    /// Replace saved project policy without resetting history or build acknowledgements.
    pub fn restore_project_acknowledgements(&mut self, keys: BTreeSet<JobKey>) {
        self.project_acknowledgements = keys;
    }
    pub fn observe(
        &mut self,
        report: &PollReport,
        settings: &NotificationSettings,
    ) -> Vec<Notification> {
        self.views = report.jobs.clone();
        self.cancelled = report.cancelled;
        self.history.retain(|key, _| self.views.contains_key(key));
        self.build_acknowledgements
            .retain(|key, _| self.views.contains_key(key));
        self.project_acknowledgements
            .retain(|key| self.views.contains_key(key));
        let mut notifications = Vec::new();
        for (key, view) in &self.views {
            if self.cancelled || view.error.is_some() {
                continue;
            }
            let current = observed(view);
            if current.is_some()
                && self
                    .build_acknowledgements
                    .get(key)
                    .is_some_and(|ack| eligible(view) != Some(*ack))
            {
                self.build_acknowledgements.remove(key);
            }
            let kind = match self.history.entry(key.clone()) {
                Entry::Vacant(entry) => {
                    entry.insert(History::seed(current));
                    None
                }
                Entry::Occupied(mut entry) => entry
                    .get_mut()
                    .advance(current, settings.treat_unstable_as_failed),
            };
            if let Some(kind) = kind
                && settings.enabled
                && !settings.muted.contains(&kind)
                && !self.is_acknowledged(key)
            {
                // A history event always has an observed build.
                let build = current.expect("history events require a build").build;
                notifications.push(Notification {
                    key: key.clone(),
                    path: view.path.clone(),
                    build_number: build.number,
                    result: build.result,
                    kind,
                });
            }
        }
        notifications
    }
    pub fn acknowledge_build(&mut self, key: &JobKey) -> bool {
        if self.cancelled {
            return false;
        }
        let Some(build) = self.views.get(key).and_then(eligible) else {
            return false;
        };
        self.build_acknowledgements.insert(key.clone(), build);
        true
    }
    pub fn can_acknowledge_build(&self, key: &JobKey) -> bool {
        !self.cancelled && self.views.get(key).and_then(eligible).is_some()
    }
    pub fn clear_build_acknowledgement(&mut self, key: &JobKey) -> bool {
        self.build_acknowledgements.remove(key).is_some()
    }
    pub fn set_project_acknowledged(&mut self, key: &JobKey, acknowledged: bool) -> bool {
        if !self.views.contains_key(key) {
            return false;
        }
        if acknowledged {
            self.project_acknowledgements.insert(key.clone());
        } else {
            self.project_acknowledgements.remove(key);
        }
        true
    }
    pub fn is_acknowledged(&self, key: &JobKey) -> bool {
        let Some(view) = self.views.get(key) else {
            return false;
        };
        !self.cancelled
            && view.error.is_none()
            && (self.project_acknowledgements.contains(key)
                || self
                    .build_acknowledgements
                    .get(key)
                    .is_some_and(|ack| eligible(view) == Some(*ack)))
    }
    pub fn tray(&self) -> BuildStatus {
        aggregate(self.tray_jobs().map(|(_, _, status)| status))
    }

    pub(crate) fn tray_jobs(&self) -> impl Iterator<Item = (&JobKey, &JobView, BuildStatus)> {
        self.views.iter().map(|(key, view)| {
            let raw = view.status();
            let status = if self.cancelled {
                BuildStatus {
                    result: raw.result.max(BuildResult::Indeterminate),
                    building: false,
                    stuck: false,
                }
            } else if self.is_acknowledged(key) {
                let project = self.project_acknowledgements.contains(key);
                BuildStatus {
                    result: BuildResult::Successful,
                    building: !project && raw.building,
                    stuck: !project && raw.stuck,
                }
            } else {
                raw
            };
            (key, view, status)
        })
    }
}
