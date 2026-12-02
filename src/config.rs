//! Validated non-secret settings. ConfigStore is the single writer for its file.

use crate::alerts::{DeliverySettings, SoundKind, portable_wav_path};
use crate::jenkins::{DiscoveredJob, JobEntry, directory_url, validated_resource};
use crate::notifications::{Notification, NotificationSettings};
use atomicwrites::{AllowOverwrite, AtomicFile};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
mod controller_certificate;
pub use controller_certificate::ControllerCertificate;
pub(crate) use controller_certificate::MAX_CONTROLLER_CERTIFICATE_PEM_BYTES;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigError {
    InvalidUrl,
    DuplicateServer,
    UnknownServer,
    InvalidSelection,
    InvalidDocument,
    UnsupportedVersion,
    Storage,
    InvalidRefreshInterval,
    InvalidSoundPath,
    InvalidCertificate,
    Busy,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServerSettings {
    pub display_name: String,
    /// Normalized relative job directory -> hierarchical name components.
    pub selected: BTreeMap<String, Vec<String>>,
    acknowledged: BTreeSet<String>,
    certificate: Option<ControllerCertificate>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MonitorLayout {
    #[default]
    Detailed,
    Compact,
    Table,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Configuration {
    dark_theme: bool,
    monitor_layout: MonitorLayout,
    show_project_display_names: bool,
    status_window_icon: bool,
    automatic_update_checks: bool,
    refresh_interval_seconds: u64,
    notifications: NotificationSettings,
    delivery: DeliverySettings,
    custom_sounds: BTreeMap<SoundKind, String>,
    servers: BTreeMap<String, ServerSettings>,
}

fn default_refresh_interval() -> u64 {
    15
}
fn default_automatic_update_checks() -> bool {
    true
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            dark_theme: false,
            monitor_layout: MonitorLayout::default(),
            show_project_display_names: false,
            status_window_icon: false,
            automatic_update_checks: default_automatic_update_checks(),
            refresh_interval_seconds: default_refresh_interval(),
            notifications: NotificationSettings::default(),
            delivery: DeliverySettings::default(),
            custom_sounds: BTreeMap::new(),
            servers: BTreeMap::new(),
        }
    }
}

impl Configuration {
    pub fn dark_theme(&self) -> bool {
        self.dark_theme
    }
    pub fn set_dark_theme(&mut self, enabled: bool) {
        self.dark_theme = enabled;
    }
    pub fn monitor_layout(&self) -> MonitorLayout {
        self.monitor_layout
    }
    pub fn set_monitor_layout(&mut self, layout: MonitorLayout) {
        self.monitor_layout = layout;
    }
    pub fn compact_monitor(&self) -> bool {
        self.monitor_layout == MonitorLayout::Compact
    }
    pub fn set_compact_monitor(&mut self, enabled: bool) {
        self.set_monitor_layout(if enabled {
            MonitorLayout::Compact
        } else {
            MonitorLayout::Detailed
        });
    }
    pub fn is_project_acknowledged(&self, key: &crate::polling::JobKey) -> bool {
        self.servers
            .get(&key.controller)
            .is_some_and(|server| server.acknowledged.contains(&key.relative_url))
    }

    pub fn project_acknowledgements(&self) -> BTreeSet<crate::polling::JobKey> {
        self.servers
            .iter()
            .flat_map(|(controller, server)| {
                server
                    .acknowledged
                    .iter()
                    .map(move |relative_url| crate::polling::JobKey {
                        controller: controller.clone(),
                        relative_url: relative_url.clone(),
                    })
            })
            .collect()
    }

    pub fn set_project_acknowledged(
        &mut self,
        key: &crate::polling::JobKey,
        acknowledged: bool,
    ) -> Result<(), ConfigError> {
        let server = self
            .servers
            .get_mut(&key.controller)
            .ok_or(ConfigError::UnknownServer)?;
        if !server.selected.contains_key(&key.relative_url) {
            return Err(ConfigError::InvalidSelection);
        }
        if acknowledged {
            server.acknowledged.insert(key.relative_url.clone());
        } else {
            server.acknowledged.remove(&key.relative_url);
        }
        Ok(())
    }

    pub fn show_project_display_names(&self) -> bool {
        self.show_project_display_names
    }
    pub fn set_show_project_display_names(&mut self, enabled: bool) {
        self.show_project_display_names = enabled;
    }

    pub fn status_window_icon(&self) -> bool {
        self.status_window_icon
    }
    pub fn set_status_window_icon(&mut self, enabled: bool) {
        self.status_window_icon = enabled;
    }

    /// Add a validated import while preserving existing endpoints and event filters.
    pub fn merge_import(&mut self, source: &Self, preferences: bool) -> Result<(), ConfigError> {
        if source
            .servers
            .keys()
            .any(|key| self.servers.contains_key(key))
        {
            return Err(ConfigError::DuplicateServer);
        }
        if source.servers.values().any(|server| {
            server
                .selected
                .keys()
                .any(|key| !crate::jenkins::valid_job_reference(key))
        }) {
            return Err(ConfigError::InvalidSelection);
        }
        self.servers
            .extend(source.servers.iter().map(|(key, server)| {
                let mut server = server.clone();
                server.certificate = None;
                (key.clone(), server)
            }));
        if preferences {
            self.show_project_display_names = source.show_project_display_names;
            self.status_window_icon = source.status_window_icon;
            self.refresh_interval_seconds = source.refresh_interval_seconds;
            self.automatic_update_checks = source.automatic_update_checks;
            self.delivery = source.delivery;
            self.custom_sounds.clone_from(&source.custom_sounds);
            self.set_treat_unstable_as_failed(source.notifications.treat_unstable_as_failed);
        }
        Ok(())
    }
    pub fn automatic_update_checks(&self) -> bool {
        self.automatic_update_checks
    }
    pub fn set_automatic_update_checks(&mut self, enabled: bool) {
        self.automatic_update_checks = enabled;
    }
    pub fn refresh_interval_seconds(&self) -> u64 {
        self.refresh_interval_seconds
    }
    pub fn set_refresh_interval_seconds(&mut self, seconds: u64) -> Result<(), ConfigError> {
        if !(1..=1_000_000).contains(&seconds) {
            return Err(ConfigError::InvalidRefreshInterval);
        }
        self.refresh_interval_seconds = seconds;
        Ok(())
    }
    pub fn delivery(&self) -> &DeliverySettings {
        &self.delivery
    }
    pub fn set_delivery(&mut self, settings: DeliverySettings) {
        self.delivery = settings;
    }
    pub fn custom_sounds(&self) -> &BTreeMap<SoundKind, String> {
        &self.custom_sounds
    }

    pub fn set_custom_sound(&mut self, kind: SoundKind, path: &str) -> Result<(), ConfigError> {
        if path.is_empty() {
            self.custom_sounds.remove(&kind);
        } else if portable_wav_path(path) {
            self.custom_sounds.insert(kind, path.into());
        } else {
            return Err(ConfigError::InvalidSoundPath);
        }
        Ok(())
    }

    pub fn custom_sound_for(&self, events: &[Notification]) -> Option<&str> {
        events
            .iter()
            .filter_map(|event| {
                SoundKind::for_event(event, self.notifications.treat_unstable_as_failed)
            })
            .filter_map(|kind| self.custom_sounds.get_key_value(&kind))
            .min_by_key(|(kind, _)| *kind)
            .map(|(_, path)| path.as_str())
    }

    pub fn notifications(&self) -> &NotificationSettings {
        &self.notifications
    }
    pub(crate) fn set_treat_unstable_as_failed(&mut self, enabled: bool) {
        self.notifications.treat_unstable_as_failed = enabled;
    }
    pub fn set_notifications(&mut self, settings: NotificationSettings) {
        self.notifications = settings;
    }
    pub fn servers(&self) -> &BTreeMap<String, ServerSettings> {
        &self.servers
    }

    /// Look up trust by the exact normalized address used as the server key.
    pub fn controller_certificate(&self, address: &str) -> Option<&ControllerCertificate> {
        self.servers.get(address)?.certificate.as_ref()
    }

    pub fn set_controller_certificate(
        &mut self,
        address: &str,
        certificate: Option<ControllerCertificate>,
    ) -> Result<(), ConfigError> {
        let address = controller(address)?;
        let server = self
            .servers
            .get_mut(address.as_str())
            .ok_or(ConfigError::UnknownServer)?;
        if certificate.is_some() && address.scheme() != "https" {
            return Err(ConfigError::InvalidCertificate);
        }
        server.certificate = certificate;
        Ok(())
    }

    pub fn add_server(&mut self, url: &str, display_name: &str) -> Result<String, ConfigError> {
        let key = controller(url)?.to_string();
        if self.servers.contains_key(&key) {
            return Err(ConfigError::DuplicateServer);
        }
        self.servers.insert(
            key.clone(),
            ServerSettings {
                display_name: display_name.into(),
                selected: BTreeMap::new(),
                acknowledged: BTreeSet::new(),
                certificate: None,
            },
        );
        Ok(key)
    }

    pub fn edit_server(
        &mut self,
        old_url: &str,
        new_url: &str,
        display_name: &str,
    ) -> Result<String, ConfigError> {
        let old = controller(old_url)?.to_string();
        let new = controller(new_url)?.to_string();
        let mut settings = self
            .servers
            .get(&old)
            .cloned()
            .ok_or(ConfigError::UnknownServer)?;
        if old != new && self.servers.contains_key(&new) {
            return Err(ConfigError::DuplicateServer);
        }
        if old != new {
            settings.certificate = None;
        }
        settings.display_name = display_name.into();
        self.servers.remove(&old);
        self.servers.insert(new.clone(), settings);
        Ok(new)
    }

    pub fn remove_server(&mut self, url: &str) -> Result<(), ConfigError> {
        let key = controller(url)?;
        self.servers
            .remove(key.as_str())
            .map(|_| ())
            .ok_or(ConfigError::UnknownServer)
    }

    /// Select/unselect a batch atomically. Unmentioned jobs remain unchanged.
    pub fn set_selected(
        &mut self,
        server: &str,
        jobs: &[DiscoveredJob],
        selected: bool,
    ) -> Result<(), ConfigError> {
        let base = controller(server)?;
        let settings = self
            .servers
            .get_mut(base.as_str())
            .ok_or(ConfigError::UnknownServer)?;
        let mut staged = settings.selected.clone();
        for job in jobs {
            let url =
                validated_resource(&base, &job.job.url).map_err(|_| ConfigError::InvalidUrl)?;
            let relative = &url.path()[base.path().len()..];
            if relative.is_empty() || job.path.is_empty() || job.path.iter().any(String::is_empty) {
                return Err(ConfigError::InvalidSelection);
            }
            if selected {
                staged.insert(relative.into(), job.path.clone());
            } else {
                staged.remove(relative);
            }
        }
        settings.acknowledged.retain(|key| staged.contains_key(key));
        settings.selected = staged;
        Ok(())
    }

    pub fn clear_selected(&mut self, server: &str) -> Result<(), ConfigError> {
        let base = controller(server)?;
        let settings = self
            .servers
            .get_mut(base.as_str())
            .ok_or(ConfigError::UnknownServer)?;
        settings.selected.clear();
        settings.acknowledged.clear();
        Ok(())
    }
}

/// Own one store per path. Mutations publish only after atomic persistence.
pub struct ConfigStore {
    path: PathBuf,
    current: Configuration,
    suspended: bool,
}

impl ConfigStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        Self::open_path(path.as_ref())
    }

    fn open_path(path: &Path) -> Result<Self, ConfigError> {
        if path.file_name().is_none() {
            return Err(ConfigError::Storage);
        }
        let path = path.to_owned();
        let current = match fs::read(&path) {
            Ok(bytes) => decode(&bytes)?,
            Err(error) if error.kind() == ErrorKind::NotFound => Configuration::default(),
            Err(_) => return Err(ConfigError::Storage),
        };
        Ok(Self {
            path,
            current,
            suspended: false,
        })
    }

    pub(crate) fn suspend(&mut self) -> PathBuf {
        self.suspended = true;
        self.path.clone()
    }

    pub fn config(&self) -> &Configuration {
        &self.current
    }

    pub fn update<T>(
        &mut self,
        change: impl FnOnce(&mut Configuration) -> Result<T, ConfigError>,
    ) -> Result<T, ConfigError> {
        if self.suspended {
            return Err(ConfigError::Busy);
        }
        let mut candidate = self.current.clone();
        let output = change(&mut candidate)?;
        self.persist(candidate)?;
        Ok(output)
    }

    fn persist(&mut self, candidate: Configuration) -> Result<(), ConfigError> {
        let bytes = encode(&candidate);
        let parent = self
            .path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent).map_err(|_| ConfigError::Storage)?;
        let write =
            || AtomicFile::new(&self.path, AllowOverwrite).write(|file| file.write_all(&bytes));
        #[cfg(windows)]
        windows_write(write, || {
            std::thread::sleep(std::time::Duration::from_millis(2))
        })?;
        #[cfg(not(windows))]
        write().map_err(|_| ConfigError::Storage)?;
        self.current = candidate;
        Ok(())
    }
}

// Windows replacement can fail while a reader retains the old file. Never retry
// callback writes or unboundedly wait for permanent ACL/read-only failures.
#[cfg(windows)]
fn windows_write(
    mut write: impl FnMut() -> Result<(), atomicwrites::Error<std::io::Error>>,
    mut wait: impl FnMut(),
) -> Result<(), ConfigError> {
    let mut retries = 31;
    loop {
        match write() {
            Ok(()) => return Ok(()),
            Err(atomicwrites::Error::Internal(error))
                if retries > 0 && matches!(error.raw_os_error(), Some(5 | 32 | 33)) =>
            {
                retries -= 1;
                wait();
            }
            Err(_) => return Err(ConfigError::Storage),
        }
    }
}

#[cfg(all(test, windows))]
#[path = "../tests/support/config_windows.rs"]
mod windows_tests;

fn controller(raw: &str) -> Result<reqwest::Url, ConfigError> {
    directory_url(raw).map_err(|_| ConfigError::InvalidUrl)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    #[serde(default)]
    dark_theme: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    compact_monitor: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    monitor_layout: Option<MonitorLayout>,
    #[serde(default)]
    status_window_icon: bool,
    #[serde(default)]
    show_project_display_names: bool,
    servers: Vec<ServerDocument>,
    notifications: NotificationSettings,
    #[serde(default)]
    delivery: DeliverySettings,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    custom_sounds: BTreeMap<SoundKind, String>,
    #[serde(default = "default_refresh_interval")]
    refresh_interval_seconds: u64,
    #[serde(default = "default_automatic_update_checks")]
    automatic_update_checks: bool,
}
#[derive(Deserialize)]
struct VersionHeader {
    version: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyDocument {
    #[serde(rename = "version")]
    _version: u32,
    servers: Vec<ServerDocument>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ServerDocument {
    url: String,
    display_name: String,
    selected: Vec<SelectionDocument>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ca_certificate_pem: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SelectionDocument {
    #[serde(default)]
    acknowledged: bool,
    relative_url: String,
    path: Vec<String>,
}

fn encode(config: &Configuration) -> Vec<u8> {
    let document = Document {
        version: 2,
        dark_theme: config.dark_theme,
        compact_monitor: false,
        monitor_layout: (config.monitor_layout != MonitorLayout::Detailed)
            .then_some(config.monitor_layout),
        status_window_icon: config.status_window_icon,
        show_project_display_names: config.show_project_display_names,
        automatic_update_checks: config.automatic_update_checks,
        refresh_interval_seconds: config.refresh_interval_seconds,
        notifications: config.notifications.clone(),
        delivery: config.delivery,
        custom_sounds: config.custom_sounds.clone(),
        servers: config
            .servers
            .iter()
            .map(|(url, settings)| ServerDocument {
                url: url.clone(),
                display_name: settings.display_name.clone(),
                ca_certificate_pem: settings
                    .certificate
                    .as_ref()
                    .map(ControllerCertificate::pem),
                selected: settings
                    .selected
                    .iter()
                    .map(|(relative_url, path)| SelectionDocument {
                        relative_url: relative_url.clone(),
                        acknowledged: settings.acknowledged.contains(relative_url),
                        path: path.clone(),
                    })
                    .collect(),
            })
            .collect(),
    };
    // These concrete schema types contain no fallible/custom serializers.
    serde_json::to_vec_pretty(&document)
        .expect("non-secret configuration schema is JSON serializable")
}

fn decode(bytes: &[u8]) -> Result<Configuration, ConfigError> {
    let header: VersionHeader =
        serde_json::from_slice(bytes).map_err(|_| ConfigError::InvalidDocument)?;
    let (
        servers,
        notifications,
        delivery,
        custom_sounds,
        interval,
        automatic_update_checks,
        show_project_display_names,
        status_window_icon,
        dark_theme,
        monitor_layout,
    ) = match header.version {
        1 => {
            let document: LegacyDocument =
                serde_json::from_slice(bytes).map_err(|_| ConfigError::InvalidDocument)?;
            (
                document.servers,
                NotificationSettings::default(),
                DeliverySettings::default(),
                BTreeMap::new(),
                default_refresh_interval(),
                default_automatic_update_checks(),
                false,
                false,
                false,
                MonitorLayout::default(),
            )
        }
        2 => {
            let document: Document =
                serde_json::from_slice(bytes).map_err(|_| ConfigError::InvalidDocument)?;
            (
                document.servers,
                document.notifications,
                document.delivery,
                document.custom_sounds,
                document.refresh_interval_seconds,
                document.automatic_update_checks,
                document.show_project_display_names,
                document.status_window_icon,
                document.dark_theme,
                document
                    .monitor_layout
                    .unwrap_or(if document.compact_monitor {
                        MonitorLayout::Compact
                    } else {
                        MonitorLayout::Detailed
                    }),
            )
        }
        _ => return Err(ConfigError::UnsupportedVersion),
    };
    if custom_sounds.values().any(|path| !portable_wav_path(path)) {
        return Err(ConfigError::InvalidSoundPath);
    }
    let mut config = Configuration {
        dark_theme,
        monitor_layout,
        show_project_display_names,
        status_window_icon,
        automatic_update_checks,
        servers: BTreeMap::new(),
        notifications,
        delivery,
        custom_sounds,
        refresh_interval_seconds: default_refresh_interval(),
    };
    config.set_refresh_interval_seconds(interval)?;
    for server in servers {
        let key = config.add_server(&server.url, &server.display_name)?;
        if let Some(pem) = server.ca_certificate_pem {
            config
                .set_controller_certificate(&key, Some(ControllerCertificate::from_pem(&pem)?))?;
        }
        let mut jobs = Vec::new();
        let mut acknowledged = Vec::new();
        for selection in server.selected {
            if selection.relative_url.starts_with('/') || selection.relative_url.contains("://") {
                return Err(ConfigError::InvalidSelection);
            }
            if selection.acknowledged {
                acknowledged.push(selection.relative_url.clone());
            }
            jobs.push(DiscoveredJob {
                path: selection.path,
                job: JobEntry {
                    name: String::new(),
                    url: format!("{key}{}", selection.relative_url),
                    class: None,
                    color: None,
                },
            });
        }
        config.set_selected(&key, &jobs, true)?;
        for relative_url in acknowledged {
            config.set_project_acknowledged(
                &crate::polling::JobKey {
                    controller: key.clone(),
                    relative_url,
                },
                true,
            )?;
        }
    }
    Ok(config)
}
