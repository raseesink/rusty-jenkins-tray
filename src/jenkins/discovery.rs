use super::{JenkinsClient, JobEntry, ReadError};
use std::collections::HashSet;

/// A selectable leaf job and its unambiguous hierarchy of local name components.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscoveredJob {
    pub path: Vec<String>,
    pub job: JobEntry,
}

/// Failure to obtain a complete discovery result. No partial list is returned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiscoveryError {
    Read(ReadError),
    LimitExceeded,
    Cancelled,
}

impl JenkinsClient {
    /// Find all selectable leaf jobs in depth-first server order.
    /// The resource budget includes the controller, containers and leaves.
    /// Duplicate normalized destinations are free; zero forbids even the root read.
    pub fn discover(&self, max_resources: usize) -> Result<Vec<DiscoveredJob>, DiscoveryError> {
        self.discover_until(max_resources, &|| false)
    }
    /// Cancellation is cooperative: the current bounded HTTP read may finish.
    pub fn discover_until(
        &self,
        max_resources: usize,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, DiscoveryError> {
        if cancelled() {
            return Err(DiscoveryError::Cancelled);
        }
        if max_resources == 0 {
            return Err(DiscoveryError::LimitExceeded);
        }
        let mut seen = HashSet::from([self.base.to_string()]);
        let mut pending: Vec<_> = self
            .children(self.base.as_str())
            .map_err(DiscoveryError::Read)?
            .into_iter()
            .rev()
            .map(|entry| (entry, Vec::<String>::new()))
            .collect();
        let mut jobs = Vec::new();
        while let Some((mut entry, mut path)) = pending.pop() {
            if cancelled() {
                return Err(DiscoveryError::Cancelled);
            }
            let url = self
                .resource_url(&entry.url)
                .map_err(DiscoveryError::Read)?;
            if !seen.insert(url.to_string()) {
                continue;
            }
            if seen.len() > max_resources {
                return Err(DiscoveryError::LimitExceeded);
            }
            entry.url = url.to_string();
            path.push(entry.name.clone());
            if is_container(&entry) {
                let children = self.children(url.as_str()).map_err(DiscoveryError::Read)?;
                for child in children.into_iter().rev() {
                    pending.push((child, path.clone()));
                }
            } else {
                jobs.push(DiscoveredJob { path, job: entry });
            }
        }
        if cancelled() {
            return Err(DiscoveryError::Cancelled);
        }
        Ok(jobs)
    }
}

fn is_container(entry: &JobEntry) -> bool {
    matches!(
        entry.class.as_deref(),
        Some(
            "com.cloudbees.hudson.plugins.folder.Folder"
                | "org.jenkinsci.plugins.workflow.multibranch.WorkflowMultiBranchProject"
                | "jenkins.branch.OrganizationFolder"
        )
    ) || entry.color.is_none()
}
