//! Explicit HTTPS update operations. No feed is configured or requested by app startup.
use super::{
    MAX_MANIFEST_BYTES, MetadataError, Target, VerifiedRelease, artifact::ArtifactError,
    download_url, verify_release,
};
use reqwest::{
    Certificate, Url,
    blocking::{Client, Response},
    header::{CONTENT_ENCODING, LOCATION},
    redirect::Policy,
};
use std::{
    collections::HashSet,
    io::Read,
    net::SocketAddr,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportError {
    Configuration,
    Cancelled,
    Timeout,
    Network,
    Body,
    Http(u16),
    Redirect,
    Encoding,
    Size,
    SignatureLength,
    Metadata(MetadataError),
    Artifact(ArtifactError),
}
impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Configuration => f.write_str("Update transport configuration is invalid."),
            Self::Cancelled => f.write_str("Update request was cancelled."),
            Self::Timeout => f.write_str("Update network time budget expired."),
            Self::Network => f.write_str("Unable to establish a trusted update connection."),
            Self::Body => f.write_str("Unable to read the complete update response."),
            Self::Http(status) => write!(f, "Update server returned HTTP {status}."),
            Self::Redirect => {
                f.write_str("Update redirect is unsafe, ambiguous or exceeds the hop limit.")
            }
            Self::Encoding => f.write_str("Update response must use identity content encoding."),
            Self::Size => f.write_str("Update response exceeds its byte limit."),
            Self::SignatureLength => {
                f.write_str("Update signature must contain exactly 64 raw bytes.")
            }
            Self::Metadata(error) => write!(f, "Update metadata: {error}"),
            Self::Artifact(error) => write!(f, "Update artifact: {error}"),
        }
    }
}
impl std::error::Error for TransportError {}

pub struct Feed {
    manifest: Url,
    signature: Url,
    key: [u8; 32],
}
impl Feed {
    pub fn new(manifest: &str, signature: &str, key: [u8; 32]) -> Result<Self, TransportError> {
        let manifest = download_url(manifest).map_err(|_| TransportError::Configuration)?;
        let signature = download_url(signature).map_err(|_| TransportError::Configuration)?;
        if manifest.origin() != signature.origin() {
            return Err(TransportError::Configuration);
        }
        Ok(Self {
            manifest,
            signature,
            key,
        })
    }
}

/// Trusted application configuration only; it cannot disable TLS or add credentials.
#[derive(Clone)]
pub struct NetworkOptions {
    pub timeout: Duration,
    pub roots: Vec<Certificate>,
    pub dns_overrides: Vec<(String, SocketAddr)>,
    pub redirect_origins: Vec<String>,
}
impl Default for NetworkOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            roots: Vec::new(),
            dns_overrides: Vec::new(),
            redirect_origins: Vec::new(),
        }
    }
}
pub struct UpdateClient {
    http: Client,
    timeout: Duration,
    redirects: HashSet<String>,
}
impl UpdateClient {
    pub fn new(timeout: Duration) -> Result<Self, TransportError> {
        Self::with_options(NetworkOptions {
            timeout,
            ..Default::default()
        })
    }
    pub fn with_options(options: NetworkOptions) -> Result<Self, TransportError> {
        if options.timeout.is_zero() || options.timeout > Duration::from_secs(300) {
            return Err(TransportError::Configuration);
        }
        let mut redirects = HashSet::new();
        for origin in options.redirect_origins {
            let url = download_url(&origin).map_err(|_| TransportError::Configuration)?;
            if url.path() != "/" {
                return Err(TransportError::Configuration);
            }
            redirects.insert(url.origin().ascii_serialization());
        }
        let mut builder = Client::builder()
            .https_only(true)
            .no_proxy()
            .cookie_store(false)
            .referer(false)
            .redirect(Policy::none())
            .retry(reqwest::retry::never())
            .no_gzip()
            .no_brotli()
            .no_deflate()
            .no_zstd()
            .tls_danger_accept_invalid_certs(false)
            .tls_danger_accept_invalid_hostnames(false)
            .timeout(options.timeout)
            .connect_timeout(options.timeout)
            .user_agent(concat!("RustyJenkinsTray/", env!("CARGO_PKG_VERSION")));
        for root in options.roots {
            builder = builder.add_root_certificate(root);
        }
        for (host, address) in options.dns_overrides {
            builder = builder.resolve(&host, address);
        }
        let http = builder.build().map_err(|_| TransportError::Configuration)?;
        Ok(Self {
            http,
            timeout: options.timeout,
            redirects,
        })
    }

    pub fn check(
        &self,
        feed: &Feed,
        installed: &str,
        target: Target,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
    ) -> Result<Option<VerifiedRelease>, TransportError> {
        let start = Instant::now();
        let mut response = self.get(&feed.manifest, start, cancelled)?;
        let bytes = self.read_limited(&mut response, MAX_MANIFEST_BYTES, start, cancelled)?;
        let mut response = self.get(&feed.signature, start, cancelled)?;
        let signature = self.read_limited(&mut response, 64, start, cancelled)?;
        let signature = signature
            .as_slice()
            .try_into()
            .map_err(|_| TransportError::SignatureLength)?;
        self.checkpoint(start, cancelled).and_then(|_| {
            verify_release(&bytes, signature, &feed.key, installed, target, now())
                .map_err(TransportError::Metadata)
        })
    }

    /// A synchronous network operation: run on a worker, not the native event thread.
    pub fn download(
        &self,
        release: &VerifiedRelease,
        output: &Path,
        now: &mut dyn FnMut() -> u64,
        cancelled: &AtomicBool,
    ) -> Result<(), TransportError> {
        let start = Instant::now();
        self.checkpoint(start, cancelled)?;
        let timestamp = now();
        if timestamp < release.published_at || timestamp >= release.expires_at {
            return Err(TransportError::Artifact(ArtifactError::Freshness));
        }
        let mut response = self.get(release.url(), start, cancelled)?;
        if response
            .content_length()
            .is_some_and(|length| length != release.size())
        {
            return Err(TransportError::Artifact(ArtifactError::Size));
        }
        release
            .publish_artifact(&mut response, output, now, cancelled)
            .map_err(TransportError::Artifact)
    }

    fn checkpoint(
        &self,
        start: Instant,
        cancelled: &AtomicBool,
    ) -> Result<Duration, TransportError> {
        if cancelled.load(Ordering::Acquire) {
            return Err(TransportError::Cancelled);
        }
        self.timeout
            .checked_sub(start.elapsed())
            .filter(|remaining| !remaining.is_zero())
            .ok_or(TransportError::Timeout)
    }

    fn get(
        &self,
        initial: &Url,
        start: Instant,
        cancelled: &AtomicBool,
    ) -> Result<Response, TransportError> {
        let origin = initial.origin().ascii_serialization();
        let mut url = initial.clone();
        let mut hops = 0;
        loop {
            let remaining = self.checkpoint(start, cancelled)?;
            let response = self
                .http
                .get(url.clone())
                .header("Accept-Encoding", "identity")
                .timeout(remaining)
                .send()
                .map_err(|error| {
                    if error.is_timeout() {
                        TransportError::Timeout
                    } else {
                        TransportError::Network
                    }
                })?;
            self.checkpoint(start, cancelled)?;
            let status = response.status().as_u16();
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                if hops == 3 {
                    return Err(TransportError::Redirect);
                }
                let mut locations = response.headers().get_all(LOCATION).iter();
                let raw = locations.next().ok_or(TransportError::Redirect)?;
                if locations.next().is_some() {
                    return Err(TransportError::Redirect);
                }
                let next = redirect_url(&url, raw.to_str().map_err(|_| TransportError::Redirect)?)?;
                let next_origin = next.origin().ascii_serialization();
                if next_origin != origin && !self.redirects.contains(&next_origin) {
                    return Err(TransportError::Redirect);
                }
                url = next;
                hops += 1;
                continue;
            }
            if status != 200 {
                return Err(TransportError::Http(status));
            }
            if response
                .headers()
                .get_all(CONTENT_ENCODING)
                .iter()
                .any(|value| !value.as_bytes().eq_ignore_ascii_case(b"identity"))
            {
                return Err(TransportError::Encoding);
            }
            return Ok(response);
        }
    }

    fn read_limited(
        &self,
        response: &mut Response,
        limit: usize,
        start: Instant,
        cancelled: &AtomicBool,
    ) -> Result<Vec<u8>, TransportError> {
        if response
            .content_length()
            .is_some_and(|length| length > limit as u64)
        {
            return Err(TransportError::Size);
        }
        let mut bytes = Vec::new();
        let mut buffer = [0; 8192];
        loop {
            let capacity = (limit + 1 - bytes.len()).min(buffer.len());
            let read = self.checkpoint(start, cancelled).and_then(|_| {
                response
                    .read(&mut buffer[..capacity])
                    .map_err(|_| TransportError::Body)
            });
            // Observe stop conditions even when the body read failed; a known deadline
            // or cancellation takes precedence over a generic response-body error.
            let read = self.checkpoint(start, cancelled).and(read)?;
            if read == 0 {
                return Ok(bytes);
            }
            bytes.extend_from_slice(&buffer[..read]);
            if bytes.len() > limit {
                return Err(TransportError::Size);
            }
        }
    }
}

fn redirect_url(base: &Url, raw: &str) -> Result<Url, TransportError> {
    if raw.is_empty()
        || raw.len() > 4096
        || raw
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control() || ch == '\\')
    {
        return Err(TransportError::Redirect);
    }
    let scheme = raw.split_once(':').filter(|(name, _)| {
        name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"+-.".contains(&byte))
    });
    let authority = if let Some(rest) = raw.strip_prefix("//") {
        Some(rest)
    } else if let Some((_, rest)) = scheme {
        Some(rest.strip_prefix("//").ok_or(TransportError::Redirect)?)
    } else {
        None
    };
    if let Some(authority) = authority {
        let end = authority.find(['/', '?', '#']).unwrap_or(authority.len());
        if authority[..end].is_empty() || authority[..end].contains('@') {
            return Err(TransportError::Redirect);
        }
    }
    let url = base.join(raw).map_err(|_| TransportError::Redirect)?;
    let mut without_query = url.clone();
    without_query.set_query(None);
    download_url(without_query.as_str()).map_err(|_| TransportError::Redirect)?;
    Ok(url)
}
