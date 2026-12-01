//! Browser destinations derived from configured job identity, never payload URLs.
use crate::{
    BuildResult, jenkins,
    polling::{JobKey, JobView},
};

pub struct Destinations {
    pub project: String,
    pub console: Option<String>,
    pub default: String,
}
impl Destinations {
    pub fn for_job(key: &JobKey, view: &JobView) -> Option<Self> {
        let project = project_url(key)?;
        let console = view
            .snapshot
            .as_ref()
            .and_then(|s| s.last_build.as_ref())
            .map(|build| format!("{project}{}/console", build.number));
        let status = view
            .snapshot
            .as_ref()
            .map(crate::jenkins::JobSnapshot::status)
            .unwrap_or_else(|| view.status());
        let default = if status.building
            || matches!(status.result, BuildResult::Failed | BuildResult::Unstable)
        {
            console.as_ref().unwrap_or(&project)
        } else {
            &project
        }
        .clone();
        Some(Self {
            project,
            console,
            default,
        })
    }
}

/// Jenkins renders its form when a browser opens this job's build endpoint.
pub fn parameter_form_url(key: &JobKey, view: &JobView) -> Option<String> {
    let snapshot = view.snapshot.as_ref()?;
    if view.error.is_some() || !snapshot.has_build_parameters || snapshot.buildable == Some(false) {
        return None;
    }
    project_url(key).map(|project| format!("{project}build"))
}

/// Validated configured project identity, shared by navigation and build actions.
pub fn project_url(key: &JobKey) -> Option<String> {
    let resource = &key.relative_url;
    if !jenkins::valid_job_reference(resource) {
        return None;
    }
    let mut project = jenkins::directory_url(&key.controller).ok()?;
    let suffix = if resource.ends_with('/') { "" } else { "/" };
    project.set_path(&format!("{}{resource}{suffix}", project.path()));
    Some(project.to_string())
}
