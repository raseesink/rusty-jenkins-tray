//! One in-flight explicit build action; never queue or replay submissions.
use crate::{
    config::{Configuration, ControllerCertificate},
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
    ParametersRequired,
    NotRunning,
    NotQueued,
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
            Self::ParametersRequired=>"Open Jenkins to enter this job's build parameters.",
            Self::NotRunning=>"The observed running build changed or is unavailable. Cancel and choose a current build.",
            Self::NotQueued=>"The observed queue item changed or is unavailable. Cancel and choose a current item.",
            Self::Client(_)=>"Unable to authenticate or prepare the build request. Check Jenkins before trying again.",
            Self::Worker | Self::Trigger(TriggerError::Uncertain)=>"Build request outcome is unknown. Check Jenkins before trying again.",
            Self::Trigger(_)=>"Build request failed or was rejected. Check Jenkins before trying again.",
        })
    }
}
impl std::error::Error for BuildError {}
pub trait BuildSource: Send + Sync {
    fn trigger(&self, key: &JobKey) -> Result<(), BuildError>;
    fn abort(&self, key: &JobKey, number: u64) -> Result<(), BuildError>;
    fn cancel_queue(&self, key: &JobKey, id: u64) -> Result<(), BuildError>;
    fn execute(
        &self,
        key: &JobKey,
        operation: BuildOperation,
        _certificate: Option<&ControllerCertificate>,
    ) -> Result<(), BuildError> {
        match operation {
            BuildOperation::Run => self.trigger(key),
            BuildOperation::Abort(number) => self.abort(key, number),
            BuildOperation::CancelQueue(id) => self.cancel_queue(key, id),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildOperation {
    Run,
    Abort(u64),
    CancelQueue(u64),
}
impl BuildOperation {
    pub(super) fn pending_message(self) -> String {
        match self {
            Self::Run => "Submitting build…".into(),
            Self::Abort(number) => format!("Requesting abort for build #{number}…"),
            Self::CancelQueue(id) => format!("Requesting cancellation for queue item #{id}…"),
        }
    }
    pub(super) fn success_message(self) -> String {
        match self {
            Self::Run => "Build queued.".into(),
            Self::Abort(number) => {
                format!("Abort request accepted for build #{number}. Check Jenkins for completion.")
            }
            Self::CancelQueue(id) => format!(
                "Cancellation request accepted for queue item #{id}. Check Jenkins for completion."
            ),
        }
    }
    pub(super) fn error_message(self, error: BuildError) -> String {
        match self {
            Self::Run => error.to_string(),
            Self::Abort(number) => format!("Abort request for build #{number}: {error}"),
            Self::CancelQueue(id) => {
                if error == BuildError::Trigger(TriggerError::Http(404)) {
                    format!(
                        "Queue item #{id} is no longer available or readable. Check Jenkins before trying again."
                    )
                } else {
                    format!("Cancellation request for queue item #{id}: {error}")
                }
            }
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueueTarget {
    key: JobKey,
    id: u64,
}
impl QueueTarget {
    pub fn observed(report: &crate::polling::PollReport, key: &JobKey) -> Option<Self> {
        if report.cancelled {
            return None;
        }
        let view = report.jobs.get(key)?;
        if view.error.is_some() {
            return None;
        }
        let id = view.snapshot.as_ref()?.queue_item.as_ref()?.id?;
        if id == 0 || id > i64::MAX as u64 {
            return None;
        }
        Some(Self {
            key: key.clone(),
            id,
        })
    }
    pub fn key(&self) -> &JobKey {
        &self.key
    }
    pub fn id(&self) -> u64 {
        self.id
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AbortTarget {
    key: JobKey,
    number: u64,
}
impl AbortTarget {
    pub fn observed(report: &crate::polling::PollReport, key: &JobKey) -> Option<Self> {
        if report.cancelled {
            return None;
        }
        let view = report.jobs.get(key)?;
        if view.error.is_some() {
            return None;
        }
        let build = view.snapshot.as_ref()?.last_build.as_ref()?;
        if build.building != Some(true) || build.number == 0 {
            return None;
        }
        Some(Self {
            key: key.clone(),
            number: build.number,
        })
    }
    pub fn key(&self) -> &JobKey {
        &self.key
    }
    pub fn number(&self) -> u64 {
        self.number
    }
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
    fn cancel_queue(&self, key: &JobKey, id: u64) -> Result<(), BuildError> {
        self.execute(key, BuildOperation::CancelQueue(id), None)
    }
    fn abort(&self, key: &JobKey, number: u64) -> Result<(), BuildError> {
        self.execute(key, BuildOperation::Abort(number), None)
    }
    fn trigger(&self, key: &JobKey) -> Result<(), BuildError> {
        self.execute(key, BuildOperation::Run, None)
    }
    fn execute(
        &self,
        key: &JobKey,
        operation: BuildOperation,
        certificate: Option<&ControllerCertificate>,
    ) -> Result<(), BuildError> {
        let url = super::navigation::project_url(key).ok_or(BuildError::InvalidJob)?;
        let options = self.options(key, operation)?;
        let client = self
            .vault
            .client_with_certificate(&key.controller, Duration::from_secs(10), certificate)
            .map_err(BuildError::Client)?;
        match operation {
            BuildOperation::Run => client.trigger_build_with_options(&url, options.as_ref()),
            BuildOperation::Abort(number) => client.abort_build(&url, number),
            BuildOperation::CancelQueue(id) => client.cancel_queue_item(id),
        }
        .map_err(BuildError::Trigger)
    }
}
impl JenkinsBuildSource {
    fn options(
        &self,
        key: &JobKey,
        operation: BuildOperation,
    ) -> Result<Option<crate::credentials::BuildOptions>, BuildError> {
        if operation != BuildOperation::Run {
            return Ok(None);
        }
        // The vault canonicalizes this pair. Navigation has already validated
        // the target; retain both components instead of hashing an absolute URL.
        let identity = serde_json::to_string(&(&key.controller, &key.relative_url))
            .expect("job identity string pair is JSON serializable");
        self.vault
            .load_build_options(&identity)
            .map_err(|error| BuildError::Client(ClientError::Credentials(error)))
    }
}
type Pending = (JobKey, BuildOperation, JoinHandle<Result<(), BuildError>>);
pub struct BuildActions {
    pub options: super::build_options::BuildOptionsEditor,
    source: Arc<dyn BuildSource>,
    pending: Option<Pending>,
    pub last: Option<(JobKey, Result<(), BuildError>)>,
    pub last_operation: Option<BuildOperation>,
    stopped: bool,
}
impl BuildActions {
    pub fn new(source: Arc<dyn BuildSource>) -> Self {
        Self {
            options: Default::default(),
            source,
            pending: None,
            last: None,
            last_operation: None,
            stopped: false,
        }
    }
    pub fn can_submit(&self) -> bool {
        !self.stopped && self.pending.is_none() && !self.options.busy()
    }
    pub fn pending_key(&self) -> Option<&JobKey> {
        self.pending.as_ref().map(|(key, _, _)| key)
    }
    pub fn pending_operation(&self) -> Option<BuildOperation> {
        self.pending.as_ref().map(|(_, operation, _)| *operation)
    }
    pub fn request(
        &mut self,
        key: JobKey,
        configuration: &Configuration,
    ) -> Result<(), BuildError> {
        self.request_action(key, BuildOperation::Run, configuration)
    }
    pub fn request_abort(
        &mut self,
        target: AbortTarget,
        configuration: &Configuration,
    ) -> Result<(), BuildError> {
        self.request_action(
            target.key,
            BuildOperation::Abort(target.number),
            configuration,
        )
    }
    pub fn request_cancel_queue(
        &mut self,
        target: QueueTarget,
        configuration: &Configuration,
    ) -> Result<(), BuildError> {
        self.request_action(
            target.key,
            BuildOperation::CancelQueue(target.id),
            configuration,
        )
    }
    fn request_action(
        &mut self,
        key: JobKey,
        operation: BuildOperation,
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
        let certificate = configuration
            .controller_certificate(&key.controller)
            .cloned();
        self.pending = Some((
            key,
            operation,
            thread::spawn(move || source.execute(&target, operation, certificate.as_ref())),
        ));
        self.last = None;
        self.last_operation = None;
        Ok(())
    }
    pub fn poll(&mut self) -> bool {
        self.options.poll();
        if self
            .pending
            .as_ref()
            .is_some_and(|(_, _, h)| h.is_finished())
        {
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
        self.pending
            .as_ref()
            .is_none_or(|(_, _, h)| h.is_finished())
            && self.options.is_finished()
    }
    fn finish(&mut self) -> bool {
        let Some((key, operation, handle)) = self.pending.take() else {
            return false;
        };
        let result = handle.join().unwrap_or(Err(BuildError::Worker));
        let accepted = result.is_ok();
        self.last = Some((key, result));
        self.last_operation = Some(operation);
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
