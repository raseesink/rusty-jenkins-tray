//! Side-effect-free original Jenkins Tray configuration decoding.
use crate::{
    alerts::SoundKind,
    config::Configuration,
    credentials::{BuildOptions, Credentials},
    polling::JobKey,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

mod properties;
pub use properties::decode as decode_properties;

pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_SERVERS: usize = 128;
pub const MAX_PROJECTS: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImportError {
    TooLarge,
    InvalidDocument,
    InvalidSettings,
    InvalidCredentials,
    DuplicateIdentity,
}
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ImportNotice {
    CertificateValidationRequired(String),
    CustomSounds,
    SoundRequiresDesktopAlerts,
    Acknowledgements,
    LegacyPropertyOverrides(usize),
    IgnoredLegacyProperties(usize),
}

/// Contains protected secrets. No serialization; Debug exposes only counts.
pub struct ImportCandidate {
    pub configuration: Configuration,
    pub credentials: BTreeMap<String, Credentials>,
    pub build_options: BTreeMap<JobKey, BuildOptions>,
    pub notices: BTreeSet<ImportNotice>,
}
impl fmt::Debug for ImportCandidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImportCandidate")
            .field("servers", &self.configuration.servers().len())
            .field("credentials", &self.credentials.len())
            .field("build_options", &self.build_options.len())
            .field("notices", &self.notices.len())
            .finish()
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SourceFormat {
    #[default]
    Json,
    Properties,
}
pub fn decode_with_format(
    bytes: &[u8],
    format: SourceFormat,
) -> Result<ImportCandidate, ImportError> {
    match format {
        SourceFormat::Json => decode(bytes),
        SourceFormat::Properties => decode_properties(bytes),
    }
}
/// Decode caller-owned bytes; the caller must protect/clear its source buffer.
pub fn decode(bytes: &[u8]) -> Result<ImportCandidate, ImportError> {
    let document: Document =
        serde_json::from_slice(bounded_input(bytes)?).map_err(|_| ImportError::InvalidDocument)?;
    convert(document)
}
fn bounded_input(bytes: &[u8]) -> Result<&[u8], ImportError> {
    if bytes.len() > MAX_BYTES {
        return Err(ImportError::TooLarge);
    }
    Ok(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
}
fn convert(document: Document) -> Result<ImportCandidate, ImportError> {
    if document.servers.len() > MAX_SERVERS
        || document
            .servers
            .iter()
            .map(|s| s.projects.len())
            .sum::<usize>()
            > MAX_PROJECTS
    {
        return Err(ImportError::TooLarge);
    }
    let mut candidate = ImportCandidate {
        configuration: Configuration::default(),
        credentials: BTreeMap::new(),
        build_options: BTreeMap::new(),
        notices: BTreeSet::new(),
    };
    candidate
        .configuration
        .set_refresh_interval_seconds(document.general.refresh_interval_in_seconds)
        .map_err(settings_error)?;
    candidate
        .configuration
        .set_automatic_update_checks(document.general.check_for_updates);
    candidate
        .configuration
        .set_show_project_display_names(document.general.show_project_display_name_in_main_ui);
    candidate
        .configuration
        .set_delivery(crate::alerts::DeliverySettings {
            enabled: document.notifications.balloon_notifications,
            sound: document.notifications.sound_notifications,
        });
    candidate
        .configuration
        .set_status_window_icon(document.general.update_main_window_icon);
    candidate
        .configuration
        .set_treat_unstable_as_failed(document.notifications.treat_unstable_as_failed);
    for (kind, path) in [
        (SoundKind::Failed, document.notifications.failed_sound_path),
        (
            SoundKind::Succeeded,
            document.notifications.succeeded_sound_path,
        ),
        (
            SoundKind::StillFailing,
            document.notifications.still_failing_sound_path,
        ),
        (SoundKind::Fixed, document.notifications.fixed_sound_path),
    ] {
        if let Some(path) = path
            && candidate
                .configuration
                .set_custom_sound(kind, &path)
                .is_err()
        {
            candidate.notices.insert(ImportNotice::CustomSounds);
        }
    }
    if document.notifications.sound_notifications
        && !document.notifications.balloon_notifications
        && candidate.configuration.custom_sounds().is_empty()
    {
        candidate
            .notices
            .insert(ImportNotice::SoundRequiresDesktopAlerts);
    }
    for server in document.servers {
        let base = checked_directory(&server.url)?;
        let label = server
            .display_name
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(base.as_str());
        let controller = candidate
            .configuration
            .add_server(base.as_str(), label)
            .map_err(|_| ImportError::DuplicateIdentity)?;
        if server.ignore_untrusted_certificate {
            candidate
                .notices
                .insert(ImportNotice::CertificateValidationRequired(
                    controller.clone(),
                ));
        }
        if let Some([username, encoded]) = server.credentials {
            use base64::Engine;
            let mut decoded = zeroize::Zeroizing::new(vec![0; encoded.len()]);
            let length = base64::engine::general_purpose::STANDARD
                .decode_slice(encoded.as_bytes(), &mut decoded)
                .map_err(|_| ImportError::InvalidCredentials)?;
            let password = std::str::from_utf8(&decoded[..length])
                .map_err(|_| ImportError::InvalidCredentials)?;
            candidate.credentials.insert(
                controller.clone(),
                Credentials::new(&username, password)
                    .map_err(|_| ImportError::InvalidCredentials)?,
            );
        }
        let mut seen = BTreeSet::new();
        let mut jobs = Vec::new();
        for project in server.projects {
            let url = checked_directory(&project.url)?;
            let url = crate::jenkins::validated_resource(&base, url.as_str())
                .map_err(|_| ImportError::InvalidSettings)?;
            let relative = url.path()[base.path().len()..].to_owned();
            if !crate::jenkins::valid_job_reference(&relative)
                || project.name.chars().any(char::is_control)
            {
                return Err(ImportError::InvalidSettings);
            }
            if !seen.insert(relative.clone()) {
                return Err(ImportError::DuplicateIdentity);
            }
            jobs.push(crate::jenkins::DiscoveredJob {
                // Let the shared selection validator reject missing/blank legacy labels.
                path: if project.name.trim().is_empty() {
                    Vec::new()
                } else {
                    vec![project.name]
                },
                job: crate::jenkins::JobEntry {
                    name: String::new(),
                    url: url.to_string(),
                    class: None,
                    color: None,
                },
            });
            if project.acknowledged {
                candidate.notices.insert(ImportNotice::Acknowledgements);
            }
            let token = project.token.as_deref().map(|s| s.as_str()).unwrap_or("");
            let cause = project.cause.as_deref().map(|s| s.as_str()).unwrap_or("");
            if !token.is_empty() || !cause.is_empty() {
                let options =
                    BuildOptions::new(token, cause).map_err(|_| ImportError::InvalidCredentials)?;
                candidate.build_options.insert(
                    JobKey {
                        controller: controller.clone(),
                        relative_url: relative,
                    },
                    options,
                );
            }
        }
        candidate
            .configuration
            .set_selected(&controller, &jobs, true)
            .map_err(settings_error)?;
    }
    Ok(candidate)
}

fn settings_error(_: crate::config::ConfigError) -> ImportError {
    ImportError::InvalidSettings
}

fn checked_directory(raw: &str) -> Result<reqwest::Url, ImportError> {
    // Do not silently repair control characters, backslashes or dot traversal.
    let (_, tail) = raw.split_once("://").ok_or(ImportError::InvalidSettings)?;
    let path = tail.split_once('/').map(|(_, path)| path).unwrap_or("");
    if raw.trim() != raw
        || raw.chars().any(char::is_control)
        || raw.contains('\\')
        || (!path.is_empty() && !crate::jenkins::valid_job_reference(path))
    {
        return Err(ImportError::InvalidSettings);
    }
    crate::jenkins::directory_url(raw).map_err(|_| ImportError::InvalidSettings)
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    servers: Vec<Server>,
    #[serde(default, rename = "generalSettings")]
    general: General,
    #[serde(default, rename = "notificationSettings")]
    notifications: Notifications,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Server {
    url: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    credentials: Option<[zeroize::Zeroizing<String>; 2]>,
    #[serde(default)]
    ignore_untrusted_certificate: bool,
    #[serde(default)]
    projects: Vec<Project>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    name: String,
    url: String,
    #[serde(default, rename = "displayName")]
    _display_name: Option<String>,
    #[serde(default)]
    acknowledged: bool,
    #[serde(default)]
    token: Option<zeroize::Zeroizing<String>>,
    #[serde(default, rename = "causetext")]
    cause: Option<zeroize::Zeroizing<String>>,
}
#[derive(serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
struct General {
    #[serde(rename = "refreshIntervalInSeconds")]
    refresh_interval_in_seconds: u64,
    #[serde(rename = "checkForUpdates")]
    check_for_updates: bool,
    #[serde(rename = "updateMainWindowIcon")]
    update_main_window_icon: bool,
    #[serde(rename = "showProjectDisplayNameInMainUI")]
    show_project_display_name_in_main_ui: bool,
    #[serde(rename = "integrateWithClaimPlugin")]
    _claim: Option<serde::de::IgnoredAny>,
}
impl Default for General {
    fn default() -> Self {
        Self {
            refresh_interval_in_seconds: 15,
            check_for_updates: true,
            update_main_window_icon: false,
            show_project_display_name_in_main_ui: false,
            _claim: None,
        }
    }
}
#[derive(Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Notifications {
    sound_notifications: bool,
    balloon_notifications: bool,
    treat_unstable_as_failed: bool,
    failed_sound_path: Option<String>,
    succeeded_sound_path: Option<String>,
    still_failing_sound_path: Option<String>,
    fixed_sound_path: Option<String>,
}
