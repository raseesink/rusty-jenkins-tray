//! Controller drafts publish only after the non-secret store commits.
use super::projects::{DiscoveryUpdate, DiscoveryWorker, ProjectsError};
use crate::config::{ConfigError, ConfigStore, Configuration};
use crate::{jenkins::DiscoveredJob, polling::WorkerError};
use eframe::egui;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
};
mod certificate;
pub mod import_ui;
mod notification_preferences;
mod picker;
mod presentation_preferences;
mod refresh_preferences;
mod update_preferences;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum Category {
    #[default]
    ServersAndProjects,
    Notifications,
    General,
}

impl Category {
    const ALL: [(Self, &'static str); 3] = [
        (Self::ServersAndProjects, "Servers and projects"),
        (Self::Notifications, "Notifications"),
        (Self::General, "General"),
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingsError {
    Location,
    Name,
    Configuration(ConfigError),
    AuthenticationBusy,
}
impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Location => "Unable to locate the settings folder. Supply --config PATH.",
            Self::AuthenticationBusy => "Wait for the credential change to finish.",
            Self::Name => "Enter a server name.",
            Self::Configuration(ConfigError::InvalidUrl) => {
                "Enter an HTTP(S) server URL without credentials, query or fragment."
            }
            Self::Configuration(ConfigError::DuplicateServer) => {
                "That server is already configured."
            }
            Self::Configuration(ConfigError::InvalidSoundPath) => {
                "Enter an absolute path to a WAV file."
            }
            Self::Configuration(ConfigError::InvalidRefreshInterval) => {
                "Enter a whole number of seconds from 1 to 1000000."
            }
            Self::Configuration(ConfigError::InvalidCertificate) => {
                "Enter one valid public CA certificate in PEM format (up to 32 KiB)."
            }
            Self::Configuration(_) => {
                "Unable to save settings. Check the settings file and try again."
            }
        })
    }
}
impl std::error::Error for SettingsError {}

pub fn configuration_path(
    explicit: Option<&Path>,
    os_directory: Option<&Path>,
) -> Result<PathBuf, SettingsError> {
    match explicit {
        Some(path) => Ok(path.to_owned()),
        None => os_directory
            .map(|base| base.join("RustyJenkinsTray/settings.json"))
            .ok_or(SettingsError::Location),
    }
}

pub struct ControllerSettings {
    pub import: import_ui::ImportUi,
    pub authentication: super::authentication::Authentication,
    store: ConfigStore,
    category: Category,
    original: Option<String>,
    pub name: String,
    pub url: String,
    removing: bool,
    certificate: Option<certificate::Editor>,
    pub error: Option<SettingsError>,
    pub presentation_error: Option<ConfigError>,
    pub notification_error: Option<ConfigError>,
    pub(super) wav_path: String,
    sound_kind: crate::alerts::SoundKind,
    sound_draft: Option<String>,
    pub refresh_interval: String,
    pub refresh_error: Option<ConfigError>,
    pub update_error: Option<ConfigError>,
    discovery: Option<(DiscoveryWorker, Receiver<DiscoveryUpdate>)>,
    expected_discovery: Option<(u64, String)>,
    jobs: Vec<DiscoveredJob>,
    pub loading: bool,
    pub discovery_error: Option<ProjectsError>,
    pub project_search: String,
    focus_project_search: bool,
}
impl ControllerSettings {
    pub fn open(path: &Path) -> Result<Self, SettingsError> {
        ConfigStore::open(path)
            .map(|store| Self {
                import: Default::default(),
                refresh_interval: store.config().refresh_interval_seconds().to_string(),
                refresh_error: None,
                update_error: None,
                authentication: Default::default(),
                store,
                category: Category::default(),
                original: None,
                name: String::new(),
                url: String::new(),
                removing: false,
                certificate: Default::default(),
                error: None,
                notification_error: None,
                wav_path: String::new(),
                sound_kind: Default::default(),
                sound_draft: None,
                presentation_error: None,
                discovery: None,
                expected_discovery: None,
                jobs: Vec::new(),
                loading: false,
                discovery_error: None,
                project_search: String::new(),
                focus_project_search: false,
            })
            .map_err(SettingsError::Configuration)
    }
    pub fn set_project_acknowledged(
        &mut self,
        key: &crate::polling::JobKey,
        acknowledged: bool,
    ) -> Result<(), ConfigError> {
        self.store
            .update(|c| c.set_project_acknowledged(key, acknowledged))
    }
    pub fn configuration(&self) -> &Configuration {
        self.store.config()
    }
    pub fn new_server(&mut self) {
        if self.import.committing() || self.authentication.busy() {
            return;
        }
        self.authentication.bind(None);
        self.reset_projects();
        self.original = None;
        self.name.clear();
        self.url.clear();
        self.removing = false;
        self.certificate = Default::default();
        self.error = None;
    }
    pub fn select(&mut self, controller: &str) -> bool {
        if self.authentication.busy() {
            return false;
        }
        let Some(settings) = self.store.config().servers().get(controller) else {
            return false;
        };
        self.name = settings.display_name.clone();
        self.url = controller.into();
        self.original = Some(controller.into());
        self.authentication.bind(Some(controller));
        self.removing = false;
        self.certificate = Default::default();
        self.error = None;
        self.reload_projects();
        true
    }
    pub(super) fn can_open_project_picker(&self, controller: &str) -> bool {
        !self.authentication.busy()
            && !self.import.committing()
            && self.configuration().servers().contains_key(controller)
    }
    pub(super) fn open_project_picker(&mut self, controller: &str) -> bool {
        self.focus_project_search =
            self.original.as_deref() == Some(controller) || self.select(controller);
        self.focus_project_search
    }
    pub(super) fn select_servers_and_projects(&mut self) {
        self.category = Category::ServersAndProjects;
    }
    pub fn cancel(&mut self) {
        if let Some(controller) = self.original.clone() {
            self.select(&controller);
        } else {
            self.new_server();
        }
    }
    pub fn save(&mut self) -> Result<bool, SettingsError> {
        if self.authentication.busy() {
            return Err(SettingsError::AuthenticationBusy);
        }
        let name = self.name.trim();
        if name.is_empty() {
            return Err(SettingsError::Name);
        }
        let url = self.url.trim();
        let controller = self
            .store
            .update(|configuration| match &self.original {
                Some(old) => configuration.edit_server(old, url, name),
                None => configuration.add_server(url, name),
            })
            .map_err(SettingsError::Configuration)?;
        self.select(&controller);
        Ok(true)
    }
    pub fn request_remove(&mut self) {
        if self.authentication.busy() {
            return;
        }
        self.removing = self.original.is_some();
    }
    pub fn cancel_remove(&mut self) {
        self.removing = false;
    }
    pub fn confirm_remove(&mut self) -> Result<bool, SettingsError> {
        if self.authentication.busy() {
            return Err(SettingsError::AuthenticationBusy);
        }
        let Some(controller) = self.original.clone().filter(|_| self.removing) else {
            return Ok(false);
        };
        self.store
            .update(|configuration| configuration.remove_server(&controller))
            .map_err(SettingsError::Configuration)?;
        self.new_server();
        Ok(true)
    }
    /// Returns true only when this frame durably changes settings.
    pub fn show(&mut self, ui: &mut egui::Ui) -> bool {
        self.show_with(ui, None, None)
    }

    pub(super) fn show_with(
        &mut self,
        ui: &mut egui::Ui,
        alerts: Option<&mut crate::alerts::AlertService>,
        mut login: Option<&mut super::login_controls::Panel>,
    ) -> bool {
        if !self.import.opened && !self.import.committing() {
            let mut selected = self.category;
            let import = ui
                .horizontal_wrapped(|ui| {
                    for (category, label) in Category::ALL {
                        if ui
                            .add(egui::Button::selectable(self.category == category, label))
                            .clicked()
                        {
                            selected = category;
                        }
                    }
                    ui.button("Import original settings…").clicked()
                })
                .inner;
            if import || selected != self.category {
                match self.category {
                    Category::ServersAndProjects => {
                        self.cancel_remove();
                        self.authentication.clear_draft();
                    }
                    Category::General => {
                        if let Some(login) = &mut login {
                            login.dismiss();
                        }
                    }
                    Category::Notifications => {}
                }
                if import {
                    self.import.opened = true;
                } else {
                    self.category = selected;
                }
                ui.ctx().request_repaint();
            }
        }

        if self.import.opened || self.import.committing() {
            egui::ScrollArea::vertical()
                .id_salt("settings_import")
                .show(ui, |ui| self.show_import(ui));
            return false;
        }
        egui::ScrollArea::vertical()
            .id_salt(("settings_category", self.category))
            .show(ui, |ui| match self.category {
                Category::ServersAndProjects => self.servers_and_projects(ui),
                Category::Notifications => {
                    let changed = self.notification_preferences(ui);
                    super::alert_controls::show(
                        alerts,
                        ui,
                        self.configuration().delivery().sound,
                        &mut self.wav_path,
                    );
                    changed
                }
                Category::General => {
                    let changed = self.presentation_preferences(ui)
                        | self.refresh_preferences(ui)
                        | self.update_preferences(ui);
                    if let Some(login) = login {
                        login.show(ui);
                    } else {
                        ui.label("Login launch management unavailable.");
                    }
                    changed
                }
            })
            .inner
    }

    fn servers_and_projects(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.heading("Servers");
        ui.label("Choose a server to edit its connection and display name.");
        ui.add_space(12.0);
        let available = !self.authentication.busy();
        ui.columns(2, |columns| {
            let left = &mut columns[0];
            if left.add_enabled(available,egui::Button::new("New server")).clicked() {
                self.new_server();
            }
            if self.configuration().servers().is_empty() {
                left.label("No servers configured.");
            }
            let servers: Vec<_> = self
                .configuration()
                .servers()
                .iter()
                .map(|(url, server)| {
                    (
                        url.clone(),
                        server.display_name.clone(),
                        server.selected.len(),
                    )
                })
                .collect();
            egui::ScrollArea::vertical()
                .id_salt("servers")
                .max_height(220.0)
                .show(left, |ui| {
                    for (url, name, count) in servers {
                        ui.group(|ui| {
                            if ui
                                .add_enabled(available,egui::Button::selectable(self.original.as_ref() == Some(&url), name))
                                .clicked()
                            {
                                self.select(&url);
                            }
                            ui.label(egui::RichText::new(&url).small().weak());
                            ui.label(format!("{count} monitored projects"));
                        });
                    }
                });
            let right = &mut columns[1];
            right.heading(if self.original.is_some() {
                "Edit server"
            } else {
                "Add server"
            });
            let label = right.label("Server name");
            right
                .add_enabled(available,egui::TextEdit::singleline(&mut self.name))
                .labelled_by(label.id);
            let label = right.label("Server URL");
            right
                .add_enabled(available,
                    egui::TextEdit::singleline(&mut self.url).hint_text("https://jenkins.example/"),
                )
                .labelled_by(label.id);
            right.label(egui::RichText::new("Credentials stay with their saved address.").small().weak());
            if self.removing {
                right.label("Remove this server and its monitored project choices?");
                right.label("Stored credentials are kept. Forget credentials first to remove authentication too.");
                if right.add_enabled(available,egui::Button::new("Confirm removal")).clicked() {
                    match self.confirm_remove() {
                        Ok(saved) => changed = saved,
                        Err(error) => self.error = Some(error),
                    }
                }
                if right.button("Keep server").clicked() {
                    self.cancel_remove();
                }
            } else {
                right.horizontal_wrapped(|ui| {
                    if ui.add_enabled(available,egui::Button::new("Save server")).clicked() {
                        match self.save() {
                            Ok(saved) => changed = saved,
                            Err(error) => self.error = Some(error),
                        }
                    }
                    if ui.add_enabled(available,egui::Button::new("Cancel edit")).clicked() {
                        self.cancel();
                    }
                    if ui
                        .add_enabled(available && self.original.is_some(), egui::Button::new("Remove server"))
                        .clicked()
                    {
                        self.request_remove();
                    }
                });
                changed |= self.certificate_panel(right, available);
            }
            if self.certificate.is_none() && let Some(error) = self.error {
                right.colored_label(right.visuals().error_fg_color, error.to_string());
            }
        });
        self.authentication.show(ui);
        changed |= self.project_panel(ui);
        changed
    }
}
