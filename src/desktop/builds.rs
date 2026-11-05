//! One in-flight explicit build action; never queue or replay submissions.
use crate::{
    config::Configuration,
    credentials::{ClientError, CredentialVault},
    jenkins::TriggerError,
    polling::JobKey,
};
use std::{
    sync::Arc,
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildError {
    Busy,
    NotSelected,
    Stopped,
    InvalidJob,
    Client(ClientError),
    Trigger(TriggerError),
    Worker,
}
impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Busy=>"A build request is already in progress.",
            Self::NotSelected | Self::InvalidJob=>"This job is no longer available for submission.",
            Self::Stopped=>"Build submission has stopped.",
            Self::Client(_)=>"Unable to authenticate or prepare the build request. Check Jenkins before trying again.",
            Self::Worker | Self::Trigger(TriggerError::Uncertain)=>"Build request outcome is unknown. Check Jenkins before trying again.",
            Self::Trigger(_)=>"Build request failed or was rejected. Check Jenkins before trying again.",
        })
    }
}
impl std::error::Error for BuildError {}
pub trait BuildSource: Send + Sync {
    fn trigger(&self, key: &JobKey) -> Result<(), BuildError>;
}
pub struct JenkinsBuildSource {
    vault: CredentialVault,
}
impl JenkinsBuildSource {
    pub fn new(vault: CredentialVault) -> Self {
        Self { vault }
    }
}
impl BuildSource for JenkinsBuildSource {
    fn trigger(&self, key: &JobKey) -> Result<(), BuildError> {
        let url = super::navigation::project_url(key).ok_or(BuildError::InvalidJob)?;
        // The vault canonicalizes this pair. Navigation has already validated
        // the target; retain both components instead of hashing an absolute URL.
        let identity = serde_json::to_string(&(&key.controller, &key.relative_url))
            .expect("job identity string pair is JSON serializable");
        let options = self
            .vault
            .load_build_options(&identity)
            .map_err(|error| BuildError::Client(ClientError::Credentials(error)))?;
        self.vault
            .client(&key.controller, Duration::from_secs(10))
            .map_err(BuildError::Client)?
            .trigger_build_with_options(&url, options.as_ref())
            .map_err(BuildError::Trigger)
    }
}
type Pending = (JobKey, JoinHandle<Result<(), BuildError>>);
pub struct BuildActions {
    pub options: super::build_options::BuildOptionsEditor,
    source: Arc<dyn BuildSource>,
    pending: Option<Pending>,
    pub last: Option<(JobKey, Result<(), BuildError>)>,
    stopped: bool,
}
impl BuildActions {
    pub fn new(source: Arc<dyn BuildSource>) -> Self {
        Self {
            options: Default::default(),
            source,
            pending: None,
            last: None,
            stopped: false,
        }
    }
    pub fn can_submit(&self) -> bool {
        !self.stopped && self.pending.is_none() && !self.options.busy()
    }
    pub fn pending_key(&self) -> Option<&JobKey> {
        self.pending.as_ref().map(|(key, _)| key)
    }
    pub fn request(
        &mut self,
        key: JobKey,
        configuration: &Configuration,
    ) -> Result<(), BuildError> {
        if self.stopped {
            return Err(BuildError::Stopped);
        }
        if self.pending.is_some() || self.options.busy() {
            return Err(BuildError::Busy);
        }
        if !configuration
            .servers()
            .get(&key.controller)
            .is_some_and(|s| s.selected.contains_key(&key.relative_url))
        {
            return Err(BuildError::NotSelected);
        }
        let source = self.source.clone();
        let target = key.clone();
        self.pending = Some((key, thread::spawn(move || source.trigger(&target))));
        self.last = None;
        Ok(())
    }
    pub fn poll(&mut self) -> bool {
        self.options.poll();
        if self.pending.as_ref().is_some_and(|(_, h)| h.is_finished()) {
            self.finish()
        } else {
            false
        }
    }
    pub fn stop(&mut self) {
        self.stopped = true;
        self.options.stop();
    }
    pub fn is_finished(&self) -> bool {
        self.pending.as_ref().is_none_or(|(_, h)| h.is_finished()) && self.options.is_finished()
    }
    fn finish(&mut self) -> bool {
        let Some((key, handle)) = self.pending.take() else {
            return false;
        };
        let result = handle.join().unwrap_or(Err(BuildError::Worker));
        let accepted = result.is_ok();
        self.last = Some((key, result));
        accepted
    }
    pub fn join(&mut self) {
        self.stop();
        self.finish();
        if self.options.join().is_err() {
            self.options.error = Some(super::build_options::OptionsError::Worker);
        }
    }
}
impl Drop for BuildActions {
    fn drop(&mut self) {
        self.join();
    }
}
