//! Owned archive transfer and offline inspection for the current download.
use super::{
    VerifiedRelease,
    package::{InspectionError, PackageSummary},
    publisher::{PublisherError, PublisherPolicy, PublisherVerifiedPackage},
    service::unix_now,
    transport::{NetworkOptions, TransportError, UpdateClient},
};
use std::{
    fs::{File, Metadata},
    io,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

type Outcome = Result<(), Error>;
pub type DownloadTask = Box<dyn FnOnce() -> Outcome + Send>;
/// Trusted host boundary: run once on an owned background thread or fail without running.
pub type DownloadSpawner = fn(DownloadTask) -> std::io::Result<JoinHandle<Outcome>>;
fn spawn_download(task: DownloadTask) -> std::io::Result<JoinHandle<Outcome>> {
    thread::Builder::new()
        .name("release-download".into())
        .spawn(task)
}

type InspectionOutcome = Result<PackageSummary, InspectionFailure>;
pub type InspectionTask = Box<dyn FnOnce() -> InspectionOutcome + Send>;
/// Trusted host boundary: run once on an owned background thread or fail without running.
pub type InspectionSpawner = fn(InspectionTask) -> io::Result<JoinHandle<InspectionOutcome>>;
fn spawn_inspection(task: InspectionTask) -> io::Result<JoinHandle<InspectionOutcome>> {
    thread::Builder::new()
        .name("release-inspection".into())
        .spawn(task)
}

enum Pending {
    Download(JoinHandle<Outcome>),
    Inspection(JoinHandle<InspectionOutcome>),
}
impl Pending {
    fn is_finished(&self) -> bool {
        match self {
            Self::Download(handle) => handle.is_finished(),
            Self::Inspection(handle) => handle.is_finished(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Destination,
    Transport(TransportError),
    Worker,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Destination => f.write_str("Enter an absolute .zip destination of at most 4096 bytes without NUL characters."),
            Self::Transport(error) => write!(f, "{error}"),
            Self::Worker => f.write_str("The archive download worker could not complete. Check the destination before retrying."),
        }
    }
}
impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Idle,
    Downloading,
    Cancelling,
    Saved,
    Failed(Error),
    Stopped,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectionFailure {
    Package(InspectionError),
    Publisher(PublisherError),
    Worker,
}
impl std::fmt::Display for InspectionFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Package(error) => write!(f, "{error}"),
            Self::Publisher(error) => write!(f, "{error}"),
            Self::Worker => f.write_str("The package inspection worker could not complete."),
        }
    }
}
#[derive(Debug, Eq, PartialEq)]
pub enum InspectionState {
    Idle,
    Inspecting,
    Cancelling,
    Passed(PackageSummary),
    Failed(InspectionFailure),
}

pub(super) fn open_saved_archive(path: &Path) -> io::Result<(File, u64)> {
    #[cfg(target_os = "macos")]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        File::from(open(
            path,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )?)
    };
    #[cfg(target_os = "windows")]
    let file = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        require_regular_archive(std::fs::symlink_metadata(path))?;
        std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
            .open(path)?
    };
    checked_archive_handle(file)
}

fn checked_archive_handle(file: File) -> io::Result<(File, u64)> {
    let length = require_regular_archive(file.metadata())?.len();
    Ok((file, length))
}

fn require_regular_archive(metadata: io::Result<Metadata>) -> io::Result<Metadata> {
    metadata
        .ok()
        .filter(Metadata::is_file)
        .ok_or_else(|| io::Error::other("expected a regular archive"))
}

/// Trusted adapter. Keep work bounded and honor cancellation through publication.
pub trait DownloadSource: Send + Sync {
    fn download(&self, release: &VerifiedRelease, output: &Path, cancelled: &AtomicBool)
    -> Outcome;

    /// Inspect the captured file on the worker with no network requests.
    fn inspect_saved(
        &self,
        release: &VerifiedRelease,
        path: &Path,
        cancelled: &AtomicBool,
    ) -> Result<PackageSummary, InspectionError> {
        release.inspect_package(&mut open_saved_archive(path)?.0, &mut unix_now, cancelled)
    }

    /// Check the OS publisher on the exact privately prepared bytes, then dispose of them.
    fn check_saved_publisher(
        &self,
        release: &VerifiedRelease,
        path: &Path,
        policy: &PublisherPolicy,
        cancelled: &AtomicBool,
    ) -> Result<PackageSummary, InspectionFailure> {
        let (mut input, _) = open_saved_archive(path)
            .map_err(|_| InspectionFailure::Package(InspectionError::Io))?;
        let prepared = release
            .prepare_package(&mut input, &mut unix_now, cancelled)
            .map_err(InspectionFailure::Package)?;
        drop(input);
        prepared
            .verify_publisher(Some(policy), &mut unix_now, cancelled)
            .map(PublisherVerifiedPackage::into_summary)
            .map_err(InspectionFailure::Publisher)
    }
}
pub struct HttpsDownload {
    options: NetworkOptions,
    clock: Arc<dyn Fn() -> u64 + Send + Sync>,
}
impl Default for HttpsDownload {
    fn default() -> Self {
        Self::with_options(
            NetworkOptions {
                timeout: Duration::from_secs(120),
                ..Default::default()
            },
            Arc::new(unix_now),
        )
    }
}
impl HttpsDownload {
    /// Trusted transport/clock options, never downloaded input.
    pub fn with_options(
        options: NetworkOptions,
        clock: Arc<dyn Fn() -> u64 + Send + Sync>,
    ) -> Self {
        Self { options, clock }
    }
}
impl DownloadSource for HttpsDownload {
    fn download(
        &self,
        release: &VerifiedRelease,
        output: &Path,
        cancelled: &AtomicBool,
    ) -> Outcome {
        UpdateClient::with_options(self.options.clone())
            .and_then(|client| client.download(release, output, &mut || (self.clock)(), cancelled))
            .map_err(Error::Transport)
    }
}

pub struct DownloadService {
    source: Arc<dyn DownloadSource>,
    spawn: DownloadSpawner,
    spawn_inspection: InspectionSpawner,
    pending: Option<Pending>,
    cancelled: Arc<AtomicBool>,
    state: State,
    capture: Option<(VerifiedRelease, PathBuf)>,
    inspection: InspectionState,
    publisher_policy: Option<PublisherPolicy>,
    publisher_inspection: bool,
}
impl Default for DownloadService {
    fn default() -> Self {
        Self::new(Arc::new(HttpsDownload::default())).with_publisher_policy(
            PublisherPolicy::from_build_inputs(
                std::env::consts::OS,
                option_env!("RJT_UPDATE_APPLE_TEAM_ID"),
                option_env!("RJT_UPDATE_WINDOWS_CERT_SHA256"),
            ),
        )
    }
}
impl DownloadService {
    pub fn new(source: Arc<dyn DownloadSource>) -> Self {
        Self::with_spawner(source, spawn_download)
    }
    pub fn with_spawner(source: Arc<dyn DownloadSource>, spawn: DownloadSpawner) -> Self {
        Self::with_spawners(source, spawn, spawn_inspection)
    }
    pub fn with_spawners(
        source: Arc<dyn DownloadSource>,
        spawn: DownloadSpawner,
        spawn_inspection: InspectionSpawner,
    ) -> Self {
        Self {
            source,
            spawn,
            spawn_inspection,
            pending: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            state: State::Idle,
            capture: None,
            inspection: InspectionState::Idle,
            publisher_policy: None,
            publisher_inspection: false,
        }
    }
    /// A trusted host configuration input. It is independent of feed metadata.
    pub fn with_publisher_policy(mut self, policy: Option<PublisherPolicy>) -> Self {
        self.publisher_policy = policy;
        self
    }
    pub fn publisher_configured(&self) -> bool {
        self.publisher_policy.is_some()
    }
    pub fn publisher_inspection(&self) -> bool {
        self.publisher_inspection
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn destination(&self) -> Option<&Path> {
        self.capture.as_ref().map(|(_, path)| path.as_path())
    }
    pub fn version(&self) -> Option<&semver::Version> {
        self.capture.as_ref().map(|(release, _)| release.version())
    }
    pub fn can_start(&self) -> bool {
        self.state != State::Stopped && self.pending.is_none()
    }
    pub fn request(&mut self, release: &VerifiedRelease, output: PathBuf) -> bool {
        if !self.can_start() {
            return false;
        }
        self.inspection = InspectionState::Idle;
        self.publisher_inspection = false;
        if !output.is_absolute()
            || output.extension().and_then(|v| v.to_str()) != Some("zip")
            || output.as_os_str().len() > 4096
            || output.as_os_str().as_encoded_bytes().contains(&0)
        {
            self.capture = None;
            self.state = State::Failed(Error::Destination);
            return false;
        }
        self.capture = Some((release.clone(), output.clone()));
        self.cancelled = Arc::new(AtomicBool::new(false));
        let cancelled = self.cancelled.clone();
        let source = self.source.clone();
        let release = release.clone();
        match (self.spawn)(Box::new(move || {
            source.download(&release, &output, &cancelled)
        })) {
            Ok(handle) => {
                self.pending = Some(Pending::Download(handle));
                self.state = State::Downloading;
                true
            }
            Err(_) => {
                self.state = State::Failed(Error::Worker);
                false
            }
        }
    }
    pub fn inspection(&self) -> &InspectionState {
        &self.inspection
    }

    fn saved_archive(&self) -> Option<&(VerifiedRelease, PathBuf)> {
        if self.state == State::Saved && self.pending.is_none() {
            self.capture.as_ref()
        } else {
            None
        }
    }
    pub fn can_inspect(&self) -> bool {
        self.saved_archive().is_some()
    }
    pub fn inspect(&mut self) -> bool {
        self.start_inspection(None)
    }
    pub fn can_check_publisher(&self) -> bool {
        self.publisher_configured() && self.can_inspect()
    }
    pub fn check_publisher(&mut self) -> bool {
        let Some(policy) = self.publisher_policy.clone() else {
            return false;
        };
        self.start_inspection(Some(policy))
    }
    fn start_inspection(&mut self, policy: Option<PublisherPolicy>) -> bool {
        let Some((release, path)) = self.saved_archive().cloned() else {
            return false;
        };
        self.publisher_inspection = policy.is_some();
        self.cancelled = Arc::new(AtomicBool::new(false));
        let cancelled = self.cancelled.clone();
        let source = self.source.clone();
        match (self.spawn_inspection)(Box::new(move || match policy {
            Some(policy) => source.check_saved_publisher(&release, &path, &policy, &cancelled),
            None => source
                .inspect_saved(&release, &path, &cancelled)
                .map_err(InspectionFailure::Package),
        })) {
            Ok(handle) => {
                self.pending = Some(Pending::Inspection(handle));
                self.inspection = InspectionState::Inspecting;
                true
            }
            Err(_) => {
                self.inspection = InspectionState::Failed(InspectionFailure::Worker);
                false
            }
        }
    }
    pub fn poll(&mut self) {
        if self.pending.as_ref().is_some_and(Pending::is_finished) {
            self.join();
        }
    }
    pub fn cancel(&mut self) {
        if self.state == State::Stopped {
            return;
        }
        match &self.pending {
            Some(Pending::Download(_)) => self.state = State::Cancelling,
            Some(Pending::Inspection(_)) => self.inspection = InspectionState::Cancelling,
            None => return,
        }
        self.cancelled.store(true, Ordering::Release);
    }
    pub fn stop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        self.state = State::Stopped;
        self.inspection = InspectionState::Idle;
        self.publisher_inspection = false;
    }
    pub fn is_finished(&self) -> bool {
        self.pending.as_ref().is_none_or(Pending::is_finished)
    }
    /// Call only after is_finished on the event thread; Drop waits for owned work.
    pub fn join(&mut self) {
        match self.pending.take() {
            Some(Pending::Download(handle)) => {
                let result = handle.join().unwrap_or(Err(Error::Worker));
                if self.state != State::Stopped {
                    self.state = match result {
                        Ok(()) => State::Saved,
                        Err(error) => State::Failed(error),
                    };
                }
            }
            Some(Pending::Inspection(handle)) => {
                let result = handle.join();
                if self.state != State::Stopped {
                    self.inspection = match result {
                        Ok(Ok(summary)) => InspectionState::Passed(summary),
                        Ok(Err(error)) => InspectionState::Failed(error),
                        Err(_) => InspectionState::Failed(InspectionFailure::Worker),
                    };
                }
            }
            None => {}
        }
    }
}

impl Drop for DownloadService {
    fn drop(&mut self) {
        self.stop();
        self.join();
    }
}

#[cfg(all(test, windows))]
#[path = "../../tests/support/windows_archive_handle.rs"]
mod windows_archive_handle;
