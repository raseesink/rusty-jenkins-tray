//! Blocking Jenkins reads. Call from a worker, never the desktop event thread.

use crate::{BuildResult, BuildStatus};
use reqwest::{Certificate, Proxy, Url, blocking::Client, redirect::Policy};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::value::RawValue;
use std::{io::Read, time::Duration};
use zeroize::Zeroizing;

const MAX_BODY: u64 = 4 * 1024 * 1024;
const BUILD_FIELDS: &str =
    "number,timestamp,duration,estimatedDuration,result,building,url,description";

mod discovery;
mod trigger;
pub use discovery::{DiscoveredJob, DiscoveryError};
pub use trigger::TriggerError;

/// Closed, redacted errors: no response bodies, URLs, or credentials are retained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadError {
    InvalidUrl,
    InvalidTimeout,
    Http(u16),
    Transport,
    InvalidPayload,
    BodyTooLarge,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct JobEntry {
    pub name: String,
    pub url: String,
    #[serde(rename = "_class")]
    pub class: Option<String>,
    pub color: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuildSummary {
    pub number: u64,
    pub timestamp: Option<u64>,
    pub duration: Option<u64>,
    #[serde(default, deserialize_with = "estimate")]
    pub estimated_duration: Option<u64>,
    pub result: Option<String>,
    pub building: Option<bool>,
    pub url: Option<String>,
    pub description: Option<String>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub actions: Vec<Option<BuildAction>>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub culprits: Vec<Option<BuildPerson>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuildCause {
    pub short_description: Option<String>,
    pub user_name: Option<String>,
    pub upstream_project: Option<String>,
    pub upstream_build: Option<u64>,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct BuildAction {
    #[serde(default, deserialize_with = "nullable_list")]
    pub causes: Vec<Option<BuildCause>>,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuildPerson {
    pub full_name: Option<String>,
}

fn nullable_list<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<Vec<T>>::deserialize(deserializer).map(Option::unwrap_or_default)
}
fn estimate<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<u64>, D::Error> {
    let value = Option::<i128>::deserialize(deserializer)?;
    Ok(value.and_then(|value| u64::try_from(value).ok()))
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct QueueItem {
    pub id: Option<u64>,
    #[serde(default)]
    pub stuck: bool,
    #[serde(default, deserialize_with = "queue_reason")]
    pub why: Option<String>,
    #[serde(
        default,
        rename = "inQueueSince",
        deserialize_with = "queue_entry_time"
    )]
    pub in_queue_since: Option<u64>,
}

fn queue_reason<'de, D: serde::Deserializer<'de>>(source: D) -> Result<Option<String>, D::Error> {
    serde_json::Value::deserialize(source).map(|value| match value {
        serde_json::Value::String(reason) => Some(reason),
        _ => None,
    })
}

fn queue_entry_time<'de, D: serde::Deserializer<'de>>(source: D) -> Result<Option<u64>, D::Error> {
    let value = Box::<RawValue>::deserialize(source)?;
    // Parse this optional field separately so JSON numbers outside u64 do not fail the snapshot.
    Ok(value.get().parse::<u64>().ok().filter(|ms| *ms > 0))
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JobSnapshot {
    pub name: String,
    pub display_name: Option<String>,
    pub color: String,
    #[serde(default, rename = "property", deserialize_with = "parameter_property")]
    pub has_build_parameters: bool,
    #[serde(default, deserialize_with = "job_buildability")]
    pub buildable: Option<bool>,
    pub queue_item: Option<QueueItem>,
    pub last_build: Option<BuildSummary>,
    pub last_successful_build: Option<BuildSummary>,
    pub last_failed_build: Option<BuildSummary>,
}

fn parameter_property<'de, D: serde::Deserializer<'de>>(source: D) -> Result<bool, D::Error> {
    #[derive(Deserialize)]
    struct JobProperty {
        #[serde(rename = "_class")]
        class: Option<String>,
    }

    let raw = Box::<RawValue>::deserialize(source)?;
    let Ok(properties) = serde_json::from_str::<Vec<&RawValue>>(raw.get()) else {
        return Ok(false);
    };
    Ok(properties.into_iter().any(|property| {
        let json = property.get();
        json.starts_with('{')
            && serde_json::from_str::<JobProperty>(json).is_ok_and(|property| {
                property.class.as_deref() == Some("hudson.model.ParametersDefinitionProperty")
            })
    }))
}

fn job_buildability<'de, D: serde::Deserializer<'de>>(source: D) -> Result<Option<bool>, D::Error> {
    let raw = Box::<RawValue>::deserialize(source)?;
    Ok(serde_json::from_str(raw.get()).ok())
}

impl JobSnapshot {
    /// Jenkins color carries the previous result while the current build runs.
    pub fn status(&self) -> BuildStatus {
        let color = self.color.strip_suffix("_anime").unwrap_or(&self.color);
        let result = match color {
            "blue" | "green" => BuildResult::Successful,
            "yellow" => BuildResult::Unstable,
            "red" => BuildResult::Failed,
            "aborted" => BuildResult::Aborted,
            "disabled" => BuildResult::Disabled,
            "grey" | "notbuilt" => BuildResult::Indeterminate,
            _ => BuildResult::Unknown,
        };
        BuildStatus {
            result,
            building: self.color.ends_with("_anime"),
            stuck: matches!(self.queue_item, Some(QueueItem { stuck: true, .. })),
        }
    }
}

/// Reusable transport bound to a controller's origin and context directory.
/// Credentials deliberately have no Debug implementation or public accessor.
pub struct JenkinsClient {
    base: Url,
    http: Client,
    credentials: Option<(Zeroizing<String>, Zeroizing<String>)>,
}

/// Proxy policy for an individual Jenkins client.
#[derive(Default)]
pub enum ProxyRouting {
    #[default]
    System,
    Direct,
    Explicit(Box<Proxy>),
}

/// Normal TLS verification and Jenkins request policy apply to every option.
#[derive(Default)]
pub struct TransportOptions {
    pub roots: Vec<Certificate>,
    pub proxy: ProxyRouting,
}

impl JenkinsClient {
    pub fn new(
        base: &str,
        credentials: Option<(String, String)>,
        timeout: Duration,
    ) -> Result<Self, ReadError> {
        Self::with_transport(base, credentials, timeout, TransportOptions::default())
    }

    /// Add trusted roots or select a proxy without replacing the HTTP policy.
    pub fn with_transport(
        base: &str,
        credentials: Option<(String, String)>,
        timeout: Duration,
        options: TransportOptions,
    ) -> Result<Self, ReadError> {
        let credentials =
            credentials.map(|(username, token)| (Zeroizing::new(username), Zeroizing::new(token)));
        if timeout.is_zero() {
            return Err(ReadError::InvalidTimeout);
        }
        let base = directory_url(base)?;
        if !options.roots.is_empty() && base.scheme() != "https" {
            return Err(ReadError::InvalidUrl);
        }
        let builder = Client::builder().tls_certs_merge(options.roots);
        let builder = match options.proxy {
            ProxyRouting::System => builder,
            ProxyRouting::Direct => builder.no_proxy(),
            ProxyRouting::Explicit(proxy) => builder.proxy(*proxy),
        };
        let http = builder
            .timeout(timeout)
            .cookie_store(true)
            .retry(reqwest::retry::never())
            .redirect(Policy::none())
            .tls_danger_accept_invalid_certs(false)
            .tls_danger_accept_invalid_hostnames(false)
            .build()
            .map_err(transport_error)?;
        Ok(Self {
            base,
            http,
            credentials,
        })
    }

    /// Immediate children only. Classes/URLs are retained for discovery policy.
    pub fn children(&self, resource: &str) -> Result<Vec<JobEntry>, ReadError> {
        #[derive(Deserialize)]
        struct Children {
            jobs: Vec<JobEntry>,
        }
        let children: Children = self.get(resource, "jobs[name,url,_class,color]")?;
        Ok(children.jobs)
    }

    pub fn snapshot(&self, resource: &str) -> Result<JobSnapshot, ReadError> {
        let build = format!("{BUILD_FIELDS},culprits[fullName]");
        self.get(resource, &format!("name,displayName,color,property[_class],buildable,queueItem[id,stuck,why,inQueueSince],lastBuild[{build},actions[causes[shortDescription,userName,upstreamProject,upstreamBuild]]],lastSuccessfulBuild[{build}],lastFailedBuild[{build}]"))
    }

    fn resource_url(&self, resource: &str) -> Result<Url, ReadError> {
        validated_resource(&self.base, resource)
    }

    fn get<T: DeserializeOwned>(&self, resource: &str, tree: &str) -> Result<T, ReadError> {
        let mut url = self.resource_url(resource)?;
        url.set_path(&format!("{}api/json", url.path()));
        url.query_pairs_mut().append_pair("tree", tree);
        let mut request = self.http.get(url).header("Accept", "application/json");
        if let Some((username, token)) = &self.credentials {
            request = request.basic_auth(username.as_str(), Some(token.as_str()));
        }
        let response = request.send().map_err(transport_error)?;
        if !response.status().is_success() {
            return Err(ReadError::Http(response.status().as_u16()));
        }
        let mut body = Vec::new();
        response
            .take(MAX_BODY + 1)
            .read_to_end(&mut body)
            .map_err(body_error)?;
        if body.len() as u64 > MAX_BODY {
            return Err(ReadError::BodyTooLarge);
        }
        serde_json::from_slice(&body).map_err(|_| ReadError::InvalidPayload)
    }
}

pub(crate) fn validated_resource(base: &Url, resource: &str) -> Result<Url, ReadError> {
    let url = directory_url(resource)?;
    if url.origin() != base.origin() || !url.path().starts_with(base.path()) {
        return Err(ReadError::InvalidUrl);
    }
    Ok(url)
}

pub(crate) fn directory_url(raw: &str) -> Result<Url, ReadError> {
    let mut url = Url::parse(raw).map_err(|_| ReadError::InvalidUrl)?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(ReadError::InvalidUrl);
    }
    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()));
    }
    Ok(url)
}

pub(crate) fn transport_error(_: reqwest::Error) -> ReadError {
    ReadError::Transport
}
fn body_error(_: std::io::Error) -> ReadError {
    ReadError::Transport
}

/// Inspect separators without decoding the emitted Jenkins branch path.
pub(crate) fn valid_job_reference(resource: &str) -> bool {
    if resource.is_empty()
        || resource.starts_with('/')
        || resource.contains([':', '?', '#', '\\'])
        || resource.chars().any(char::is_control)
    {
        return false;
    }
    // Inspect encoded separators for traversal without changing the emitted path.
    let separators = resource.to_ascii_lowercase().replace("%2f", "/");
    for segment in separators.split('/') {
        let dots = segment.replace("%2e", ".");
        if matches!(dots.as_str(), "." | "..") || dots.contains("%5c") {
            return false;
        }
    }
    true
}
