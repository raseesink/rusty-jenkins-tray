//! Portable Jenkins monitoring domain.

pub mod alerts;
pub mod bundle;
pub mod config;
pub mod credentials;
pub mod desktop;
pub mod diagnostics;
pub mod jenkins;
pub mod legacy_import;
pub mod login;
pub mod migration;
mod native_process;
pub mod notifications;
pub mod polling;
pub mod release;
pub mod tray;
pub mod windows_package;

/// Result severity in the original Jenkins Tray ordering.
/// Unknown is lower than successful; indeterminate represents known uncertainty.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum BuildResult {
    Unknown,
    Disabled,
    Aborted,
    Successful,
    Indeterminate,
    Unstable,
    Failed,
}

impl BuildResult {
    /// Interpret a Jenkins result field. Disabled comes from job metadata.
    pub fn from_jenkins(result: Option<&str>) -> Self {
        match result {
            Some(value) if value.eq_ignore_ascii_case("SUCCESS") => Self::Successful,
            Some(value) if value.eq_ignore_ascii_case("FAILURE") => Self::Failed,
            Some(value) if value.eq_ignore_ascii_case("UNSTABLE") => Self::Unstable,
            Some(value) if value.eq_ignore_ascii_case("ABORTED") => Self::Aborted,
            Some(value) if value.eq_ignore_ascii_case("NOT_BUILT") => Self::Indeterminate,
            _ => Self::Unknown,
        }
    }
}

/// Last result and independent current activity for a job or the whole tray.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BuildStatus {
    pub result: BuildResult,
    pub building: bool,
    pub stuck: bool,
}

/// Summarize already-selected monitored jobs across all servers.
/// Empty input is unknown with no activity. The caller owns selection and
/// acknowledgement policy; this function only combines the supplied states.
pub fn aggregate(statuses: impl IntoIterator<Item = BuildStatus>) -> BuildStatus {
    statuses.into_iter().fold(
        BuildStatus {
            result: BuildResult::Unknown,
            building: false,
            stuck: false,
        },
        |summary, status| BuildStatus {
            result: summary.result.max(status.result),
            building: summary.building || status.building,
            stuck: summary.stuck || status.stuck,
        },
    )
}
