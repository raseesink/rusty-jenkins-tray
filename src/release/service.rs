//! Single owned background update check. No downloads or installation.
use super::{
    MetadataError, Target, VerifiedRelease,
    transport::{Feed, NetworkOptions, TransportError, UpdateClient},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const HOUR: Duration = Duration::from_secs(3600);
type Outcome = Result<Option<VerifiedRelease>, Error>;
type Pending = JoinHandle<Outcome>;
/// Trusted thread boundary for deterministic host-startup failure handling.
pub type CheckTask = Box<dyn FnOnce() -> Result<Option<VerifiedRelease>, Error> + Send>;
pub type CheckSpawner = fn(CheckTask) -> std::io::Result<Pending>;
fn spawn_check(task: CheckTask) -> std::io::Result<Pending> {
    thread::Builder::new()
        .name("release-check".into())
        .spawn(task)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Transport(TransportError),
    Worker,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Transport(error) => write!(f, "{error}"),
            Self::Worker => f.write_str("The update check worker could not complete."),
        }
    }
}
impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Unconfigured,
    ConfigurationError,
    Idle,
    Checking,
    Current,
    Available,
    Failed(Error),
    Stopped,
}

pub trait CheckSource: Send + Sync {
    fn check(&self, cancelled: &AtomicBool) -> Outcome;
}

pub struct HttpsSource {
    feed: Feed,
    target: Target,
    installed: String,
    options: NetworkOptions,
    clock: Arc<dyn Fn() -> u64 + Send + Sync>,
}
impl HttpsSource {
    pub fn new(feed: Feed, target: Target) -> Self {
        Self::with_options(
            feed,
            target,
            env!("CARGO_PKG_VERSION").into(),
            NetworkOptions::default(),
            Arc::new(unix_now),
        )
    }
    /// Trusted transport/clock inputs only, never values from downloaded metadata.
    pub fn with_options(
        feed: Feed,
        target: Target,
        installed: String,
        options: NetworkOptions,
        clock: Arc<dyn Fn() -> u64 + Send + Sync>,
    ) -> Self {
        Self {
            feed,
            target,
            installed,
            options,
            clock,
        }
    }
}
impl CheckSource for HttpsSource {
    fn check(&self, cancelled: &AtomicBool) -> Outcome {
        let client = UpdateClient::with_options(self.options.clone()).map_err(Error::Transport)?;
        client
            .check(
                &self.feed,
                &self.installed,
                self.target,
                &mut || (self.clock)(),
                cancelled,
            )
            .map_err(Error::Transport)
    }
}

pub fn unix_now() -> u64 {
    unix_seconds(SystemTime::now())
}
fn unix_seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs())
        .unwrap_or(0)
}

pub struct UpdateService {
    automatic: bool,
    spawn: CheckSpawner,
    source: Option<Arc<dyn CheckSource>>,
    state: State,
    release: Option<VerifiedRelease>,
    pending: Option<Pending>,
    cancelled: Arc<AtomicBool>,
    elapsed: Duration,
    next: Option<Duration>,
}
impl Default for UpdateService {
    fn default() -> Self {
        Self {
            automatic: true,
            spawn: spawn_check,
            source: None,
            state: State::Unconfigured,
            release: None,
            pending: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            elapsed: Duration::ZERO,
            next: None,
        }
    }
}
impl UpdateService {
    pub fn new(source: Arc<dyn CheckSource>) -> Self {
        Self::with_spawner(source, spawn_check)
    }
    /// Supply only a trusted host thread implementation, never downloaded input.
    pub fn with_spawner(source: Arc<dyn CheckSource>, spawn: CheckSpawner) -> Self {
        let mut service = Self::default();
        service.spawn = spawn;
        service.source = Some(source);
        service.state = State::Idle;
        service.next = Some(Duration::ZERO);
        service
    }
    pub fn packaged() -> Self {
        Self::from_build_inputs(
            option_env!("RJT_UPDATE_MANIFEST_URL"),
            option_env!("RJT_UPDATE_SIGNATURE_URL"),
            option_env!("RJT_UPDATE_PUBLIC_KEY_HEX"),
            std::env::consts::OS,
            std::env::consts::ARCH,
        )
    }
    pub fn from_build_inputs(
        manifest: Option<&str>,
        signature: Option<&str>,
        key: Option<&str>,
        os: &str,
        arch: &str,
    ) -> Self {
        if manifest.is_none() && signature.is_none() && key.is_none() {
            return Self::default();
        }
        let configured = (|| {
            let key = key?;
            if key.len() != 64
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return None;
            }
            let mut bytes = [0; 32];
            for (out, pair) in bytes.iter_mut().zip(key.as_bytes().as_chunks::<2>().0) {
                let nibble = |b: u8| {
                    if b.is_ascii_digit() {
                        b - b'0'
                    } else {
                        b - b'a' + 10
                    }
                };
                *out = (nibble(pair[0]) << 4) | nibble(pair[1]);
            }
            let public_key = ed25519_dalek::VerifyingKey::from_bytes(&bytes).ok()?;
            if public_key.is_weak() {
                return None;
            }
            let target = match (os, arch) {
                ("macos", "aarch64") => Target::MacArm64,
                ("macos", "x86_64") => Target::MacX64,
                ("windows", "x86_64") => Target::WindowsX64,
                _ => return None,
            };
            let feed = Feed::new(manifest?, signature?, bytes).ok()?;
            Some(HttpsSource::new(feed, target))
        })();
        match configured {
            Some(source) => Self::new(Arc::new(source)),
            None => {
                let mut service = Self::default();
                service.state = State::ConfigurationError;
                service
            }
        }
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn automatic(&self) -> bool {
        self.automatic
    }
    pub fn set_automatic(&mut self, enabled: bool) {
        if self.automatic == enabled {
            return;
        }
        self.automatic = enabled;
        self.next = if enabled && self.can_check() {
            Some(self.elapsed)
        } else {
            None
        };
    }
    pub fn message(&self) -> String {
        match self.state {
            State::Unconfigured => "Update checks are not configured for this build.".into(),
            State::ConfigurationError => {
                "Update publisher configuration is invalid or unsupported.".into()
            }
            State::Idle => {
                if self.automatic {
                    "An update check is scheduled for this session.".into()
                } else {
                    "No update check has run in this session. You can check manually.".into()
                }
            }
            State::Checking => "Checking for updates…".into(),
            State::Current => "Last check: no newer compatible release found.".into(),
            State::Available => format!(
                "Update available: {}.",
                self.version().expect("authenticated release")
            ),
            State::Failed(error) => format!("Update check failed. {error}"),
            State::Stopped => "Update checks stopped.".into(),
        }
    }
    pub fn version(&self) -> Option<&semver::Version> {
        self.release.as_ref().map(VerifiedRelease::version)
    }
    pub fn release(&self) -> Option<&VerifiedRelease> {
        self.release.as_ref()
    }
    pub fn can_check(&self) -> bool {
        self.source.is_some() && self.state != State::Stopped && self.pending.is_none()
    }
    pub fn request(&mut self) -> bool {
        if !self.can_check() {
            return false;
        }
        let source = self.source.as_ref().expect("configured source").clone();
        let cancelled = self.cancelled.clone();
        self.release = None;
        self.next = None;
        self.state = State::Checking;
        let result = (self.spawn)(Box::new(move || source.check(&cancelled)));
        self.started(result)
    }
    fn started(&mut self, result: std::io::Result<Pending>) -> bool {
        match result {
            Ok(handle) => {
                self.pending = Some(handle);
                true
            }
            Err(_) => {
                self.complete(Err(Error::Worker));
                false
            }
        }
    }
    fn complete(&mut self, result: Outcome) {
        if self.state == State::Stopped {
            return;
        }
        self.next = self.automatic.then(|| self.elapsed.saturating_add(HOUR));
        match result {
            Ok(Some(release)) => {
                self.state = State::Available;
                self.release = Some(release);
            }
            Ok(None) => self.state = State::Current,
            Err(error) => self.state = State::Failed(error),
        }
    }
    pub fn tick(&mut self, elapsed: Duration, now: u64) {
        self.elapsed = elapsed;
        if self.pending.as_ref().is_some_and(JoinHandle::is_finished) {
            let result = self
                .pending
                .take()
                .expect("finished check")
                .join()
                .unwrap_or(Err(Error::Worker));
            self.complete(result);
        }
        if self
            .release
            .as_ref()
            .is_some_and(|r| now < r.published_at || now >= r.expires_at)
        {
            self.release = None;
            self.state = State::Failed(Error::Transport(TransportError::Metadata(
                MetadataError::Freshness,
            )));
        }
        if self.next.is_some_and(|next| elapsed >= next) {
            self.request();
        }
    }
    pub fn stop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        self.next = None;
        self.release = None;
        self.state = State::Stopped;
    }
    pub fn is_finished(&self) -> bool {
        self.pending.as_ref().is_none_or(JoinHandle::is_finished)
    }
    /// Call only after is_finished on the event thread; Drop may wait for bounded work.
    pub fn join(&mut self) {
        if let Some(handle) = self.pending.take() {
            let _ = handle.join();
        }
    }
}
impl Drop for UpdateService {
    fn drop(&mut self) {
        self.stop();
        self.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pre_epoch_clocks_and_error_messages_remain_fixed() {
        assert_eq!(unix_seconds(UNIX_EPOCH - Duration::from_secs(1)), 0);
        assert!(unix_now() > 0);
        assert!(!Error::Worker.to_string().contains("private"));
        assert!(
            !Error::Transport(TransportError::Network)
                .to_string()
                .is_empty()
        );
    }
}
