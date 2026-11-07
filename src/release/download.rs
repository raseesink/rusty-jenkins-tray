//! Explicit captured archive transfer. No extraction, installation or implicit requests.
use super::{
    VerifiedRelease,
    service::unix_now,
    transport::{NetworkOptions, TransportError, UpdateClient},
};
use std::{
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
/// Trusted adapter. Keep work bounded and honor cancellation through publication.
pub trait DownloadSource: Send + Sync {
    fn download(&self, release: &VerifiedRelease, output: &Path, cancelled: &AtomicBool)
    -> Outcome;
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
    pending: Option<JoinHandle<Outcome>>,
    cancelled: Arc<AtomicBool>,
    state: State,
    capture: Option<(semver::Version, PathBuf)>,
}
impl Default for DownloadService {
    fn default() -> Self {
        Self::new(Arc::new(HttpsDownload::default()))
    }
}
impl DownloadService {
    pub fn new(source: Arc<dyn DownloadSource>) -> Self {
        Self::with_spawner(source, spawn_download)
    }
    pub fn with_spawner(source: Arc<dyn DownloadSource>, spawn: DownloadSpawner) -> Self {
        Self {
            source,
            spawn,
            pending: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            state: State::Idle,
            capture: None,
        }
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn destination(&self) -> Option<&Path> {
        self.capture.as_ref().map(|(_, path)| path.as_path())
    }
    pub fn version(&self) -> Option<&semver::Version> {
        self.capture.as_ref().map(|(version, _)| version)
    }
    pub fn can_start(&self) -> bool {
        self.state != State::Stopped && self.pending.is_none()
    }
    pub fn request(&mut self, release: &VerifiedRelease, output: PathBuf) -> bool {
        if !self.can_start() {
            return false;
        }
        if !output.is_absolute()
            || output.extension().and_then(|v| v.to_str()) != Some("zip")
            || output.as_os_str().len() > 4096
            || output.as_os_str().as_encoded_bytes().contains(&0)
        {
            self.capture = None;
            self.state = State::Failed(Error::Destination);
            return false;
        }
        self.capture = Some((release.version().clone(), output.clone()));
        self.cancelled = Arc::new(AtomicBool::new(false));
        let cancelled = self.cancelled.clone();
        let source = self.source.clone();
        let release = release.clone();
        match (self.spawn)(Box::new(move || {
            source.download(&release, &output, &cancelled)
        })) {
            Ok(handle) => {
                self.pending = Some(handle);
                self.state = State::Downloading;
                true
            }
            Err(_) => {
                self.state = State::Failed(Error::Worker);
                false
            }
        }
    }
    pub fn poll(&mut self) {
        if self.pending.as_ref().is_some_and(JoinHandle::is_finished) {
            self.join();
        }
    }
    pub fn cancel(&mut self) {
        if self.pending.is_some() && self.state != State::Stopped {
            self.cancelled.store(true, Ordering::Release);
            self.state = State::Cancelling;
        }
    }
    pub fn stop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        self.state = State::Stopped;
    }
    pub fn is_finished(&self) -> bool {
        self.pending.as_ref().is_none_or(JoinHandle::is_finished)
    }
    /// Call only after is_finished on the event thread; Drop waits for owned work.
    pub fn join(&mut self) {
        if let Some(handle) = self.pending.take() {
            let result = handle.join().unwrap_or(Err(Error::Worker));
            if self.state != State::Stopped {
                self.state = match result {
                    Ok(()) => State::Saved,
                    Err(error) => State::Failed(error),
                };
            }
        }
    }
}
impl Drop for DownloadService {
    fn drop(&mut self) {
        self.stop();
        self.join();
    }
}
