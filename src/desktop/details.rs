//! Deterministic, bounded display of observed build metadata; no extra reads.
use crate::{
    jenkins::{BuildCause, BuildSummary},
    polling::JobView,
    tray::clean_display_char,
};
use std::collections::BTreeSet;

#[derive(Debug, Eq, PartialEq)]
pub struct JobDetails {
    pub history: [String; 2],
    pub lines: Vec<String>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct HistoryCulprits {
    pub title: String,
    pub lines: Vec<String>,
}
impl JobDetails {
    pub fn from_view(view: &JobView) -> Self {
        let Some(snapshot) = &view.snapshot else {
            return Self {
                history: [history("Last success", None), history("Last failure", None)],
                lines: vec!["No build details available.".into()],
            };
        };
        let mut details = Self {
            history: [
                history("Last success", snapshot.last_successful_build.as_ref()),
                history("Last failure", snapshot.last_failed_build.as_ref()),
            ],
            lines: Vec::new(),
        };
        if view.error.is_some() {
            details
                .lines
                .push("Saved snapshot · the latest refresh failed.".into());
        }
        let Some(build) = &snapshot.last_build else {
            details.lines.push("No build details available.".into());
            return details;
        };
        let running = build.building.unwrap_or_else(|| snapshot.status().building);
        let result = if running {
            "Running".into()
        } else {
            text(build.result.as_deref(), 128).unwrap_or_else(|| "Unknown".into())
        };
        details.lines.extend([
            format!("Build #{}", build.number),
            format!("Result · {result}"),
            format!("Scheduled · {}", format_timestamp(build.timestamp)),
            format!("Duration · {}", format_duration(build.duration)),
            format!(
                "Estimate · {}",
                format_duration(build.estimated_duration.filter(|ms| *ms > 0))
            ),
            format!(
                "Description · {}",
                text(build.description.as_deref(), 2000).unwrap_or_else(unavailable)
            ),
        ]);
        let causes = build
            .actions
            .iter()
            .flatten()
            .flat_map(|a| a.causes.iter().flatten())
            .filter_map(cause_text);
        append_list(
            &mut details.lines,
            causes,
            "Cause",
            "More causes available in Jenkins.",
        );
        append_list(
            &mut details.lines,
            culprit_names(build),
            "Jenkins culprit",
            "More culprits available in Jenkins.",
        );
        details
    }
}
fn culprit_names(build: &BuildSummary) -> impl Iterator<Item = String> + '_ {
    build
        .culprits
        .iter()
        .flatten()
        .filter_map(|person| person.full_name.as_deref())
        .map(|name| name.trim_matches(|ch| clean_display_char(ch).is_whitespace()))
        .filter(|name| !name.is_empty())
        .map(|name| bounded(name, 256))
}

pub fn history_culprits(view: &JobView) -> impl Iterator<Item = HistoryCulprits> + '_ {
    view.snapshot
        .iter()
        .flat_map(|snapshot| {
            [
                ("Last success", snapshot.last_successful_build.as_ref()),
                ("Last failure", snapshot.last_failed_build.as_ref()),
            ]
        })
        .filter_map(|(label, build)| culprits_for_history_build(label, build?))
}

pub(super) fn last_failure_culprits(view: &JobView) -> Option<HistoryCulprits> {
    view.snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.last_failed_build.as_ref())
        .and_then(|build| culprits_for_history_build("Last failure", build))
}

fn culprits_for_history_build(label: &str, build: &BuildSummary) -> Option<HistoryCulprits> {
    let mut names = culprit_names(build).peekable();
    names.peek()?;
    let mut lines = Vec::new();
    append_list(
        &mut lines,
        names,
        "Jenkins culprit",
        "More culprits available in Jenkins.",
    );
    Some(HistoryCulprits {
        title: format!("{label} #{} · Jenkins culprits", build.number),
        lines,
    })
}

fn history(label: &str, build: Option<&BuildSummary>) -> String {
    match build {
        Some(build) => format!(
            "{label} · #{} · {}",
            build.number,
            format_timestamp(build.timestamp)
        ),
        None => format!("{label} · Not available"),
    }
}
fn unavailable() -> String {
    "Not available".into()
}

pub(super) fn queue_status(view: &JobView) -> Option<String> {
    if view.error.is_some() {
        return None;
    }
    let item = view.snapshot.as_ref()?.queue_item.as_ref()?;
    let label = if item.stuck {
        "Queued · Possibly stuck"
    } else {
        "Queued"
    };
    let mut cue = label.to_owned();
    if let Some(since) = item.in_queue_since.and_then(observed_time) {
        cue.push_str(" · Since ");
        cue.push_str(&format_utc(since));
    }
    if let Some(reason) = text(item.why.as_deref(), 256) {
        cue.push_str(" · ");
        cue.push_str(&reason);
    }
    Some(cue)
}

pub(super) fn running_estimate(
    build: &BuildSummary,
    checked_at: time::UtcDateTime,
) -> Option<String> {
    if build.building != Some(true) {
        return None;
    }
    let estimate = build.estimated_duration.filter(|ms| *ms > 0)?;
    let checked_ms = checked_at.unix_timestamp_nanos().div_euclid(1_000_000);
    let elapsed = u64::try_from(checked_ms - i128::from(build.timestamp?)).ok()?;
    use std::cmp::Ordering;
    Some(match elapsed.cmp(&estimate) {
        Ordering::Less => format!(
            "Estimated remaining · {}",
            format_duration(Some(estimate - elapsed))
        ),
        Ordering::Equal => "At estimated duration".into(),
        Ordering::Greater => format!(
            "Over estimate by {}",
            format_duration(Some(elapsed - estimate))
        ),
    })
}

pub fn format_timestamp(milliseconds: Option<u64>) -> String {
    match milliseconds.and_then(observed_time) {
        Some(dt) => format_utc(dt),
        None => unavailable(),
    }
}

pub(super) fn observed_time(milliseconds: u64) -> Option<time::UtcDateTime> {
    time::UtcDateTime::from_unix_timestamp_nanos(i128::from(milliseconds) * 1_000_000).ok()
}
pub(super) fn format_utc(dt: time::UtcDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        dt.year(),
        u8::from(dt.month()),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second()
    )
}
pub fn format_duration(milliseconds: Option<u64>) -> String {
    let Some(ms) = milliseconds else {
        return unavailable();
    };
    if ms < 1000 {
        return format!("{ms} ms");
    }
    let seconds = ms / 1000;
    if seconds < 60 {
        return format!("{seconds} s");
    }
    if seconds < 3600 {
        return format!("{} m {} s", seconds / 60, seconds % 60);
    }
    if seconds < 86400 {
        return format!(
            "{} h {} m {} s",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        );
    }
    format!(
        "{} d {} h {} m {} s",
        seconds / 86400,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}
fn bounded(value: &str, limit: usize) -> String {
    let mut chars = value.chars().map(clean_display_char);
    let mut result: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        result.pop();
        result.push('…');
    }
    result.trim().into()
}
fn text(value: Option<&str>, limit: usize) -> Option<String> {
    value.map(|s| bounded(s, limit)).filter(|s| !s.is_empty())
}
fn cause_text(cause: &BuildCause) -> Option<String> {
    if let Some(description) = text(cause.short_description.as_deref(), 256) {
        return Some(description);
    }
    if let Some(user) = text(cause.user_name.as_deref(), 256) {
        return Some(format!("Started by {user}"));
    }
    let project = text(cause.upstream_project.as_deref(), 256)?;
    let suffix = cause
        .upstream_build
        .map(|number| format!(" #{number}"))
        .unwrap_or_default();
    // Keep the build identity visible even when the project label is truncated.
    let project = bounded(
        &project,
        256 - "Upstream: ".chars().count() - suffix.chars().count(),
    );
    Some(format!("Upstream: {project}{suffix}"))
}
fn append_list(
    lines: &mut Vec<String>,
    items: impl Iterator<Item = String>,
    label: &str,
    more: &str,
) {
    let mut seen = BTreeSet::new();
    for item in items {
        let value = bounded(&item, 256);
        if !seen.insert(value.clone()) {
            continue;
        }
        if seen.len() > 10 {
            lines.push(more.into());
            break;
        }
        lines.push(format!("{label} · {value}"));
    }
    if seen.is_empty() {
        lines.push(format!("{label} · Not available"));
    }
}
