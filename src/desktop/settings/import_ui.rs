use super::*;
use crate::{
    credentials::CredentialVault,
    legacy_import::{ImportCandidate, ImportNotice},
    migration::{self, Choices, Error, Failure, Receipt},
};
use std::thread::{self, JoinHandle};

pub struct Preview {
    pub candidate: ImportCandidate,
    expected: Configuration,
}
enum Outcome {
    Read(Result<ImportCandidate, Error>, Configuration),
    Commit(Result<migration::Committed, Failure>, Option<ConfigStore>),
}
#[derive(Default)]
pub struct ImportUi {
    pub path: String,
    pub source_format: crate::legacy_import::SourceFormat,
    pub opened: bool,
    pub preview: Option<Preview>,
    pub choices: Choices,
    pub error: Option<Error>,
    pub receipt: Option<Receipt>,
    vault: Option<CredentialVault>,
    task: Option<JoinHandle<Outcome>>,
    committing: bool,
    discard: bool,
    locked: bool,
    succeeded: bool,
}
impl ImportUi {
    pub fn attach(&mut self, vault: CredentialVault) {
        self.vault = Some(vault);
    }
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }
    pub fn committing(&self) -> bool {
        self.committing || self.locked
    }
    pub fn is_finished(&self) -> bool {
        self.task.as_ref().is_none_or(JoinHandle::is_finished)
    }
    pub fn cancel(&mut self) {
        if self.committing() {
            return;
        }
        self.preview = None;
        self.opened = false;
        self.discard = true;
    }
    pub fn inspect(&mut self, expected: Configuration) -> bool {
        if self.busy() || self.locked {
            return false;
        }
        let path = PathBuf::from(self.path.trim());
        let format = self.source_format;
        self.preview = None;
        self.error = None;
        self.receipt = None;
        self.succeeded = false;
        self.opened = true;
        self.discard = false;
        self.task = Some(thread::spawn(move || {
            Outcome::Read(migration::read_source_with_format(&path, format), expected)
        }));
        true
    }
    fn start(&mut self, path: PathBuf) -> bool {
        let Some(preview) = self.preview.take() else {
            return false;
        };
        let choices = self.choices;
        let mut vault = self.vault.clone();
        self.committing = true;
        self.error = None;
        self.receipt = None;
        self.task = Some(thread::spawn(move || {
            let result = migration::commit(
                &path,
                &preview.expected,
                preview.candidate,
                choices,
                &mut vault,
            );
            let recovery = if result.is_err() {
                ConfigStore::open(&path).ok()
            } else {
                None
            };
            Outcome::Commit(result, recovery)
        }));
        true
    }
    // Only take/join a finished handle, never wait for I/O from an event callback.
    fn poll(&mut self) -> Option<ConfigStore> {
        if !self.is_finished() {
            return None;
        }
        let task = self.task.take()?;
        let was_committing = self.committing;
        self.committing = false;
        match task.join() {
            Ok(Outcome::Read(result, expected)) => {
                if !self.discard {
                    match result {
                        Ok(candidate) => {
                            self.preview = Some(Preview {
                                candidate,
                                expected,
                            })
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
                None
            }
            Ok(Outcome::Commit(result, recovery)) => match result {
                Ok(done) => {
                    self.receipt = Some(done.receipt);
                    self.succeeded = true;
                    Some(done.store)
                }
                Err(failure) => {
                    self.receipt = Some(failure.receipt);
                    self.error = Some(failure.error);
                    if recovery.is_none() {
                        self.locked = true;
                        self.error = Some(Error::Worker);
                    }
                    recovery
                }
            },
            Err(_) => {
                self.error = Some(if was_committing {
                    self.locked = true;
                    Error::Worker
                } else {
                    Error::Source
                });
                None
            }
        }
    }
    fn show(&mut self, ui: &mut egui::Ui) -> bool {
        ui.heading("Import original Jenkins Tray settings");
        ui.label(match self.source_format {
            crate::legacy_import::SourceFormat::Json=>"Select the original jenkins.configuration JSON file. Inspection does not change settings or credentials.",
            crate::legacy_import::SourceFormat::Properties=>"Select the older jenkins.properties file. Inspection does not change settings or credentials.",
        });
        if self.committing() {
            ui.label(if self.locked {"Restart the application before editing settings."} else {"Import is saving in the background. Accepted writes will finish before the app quits."});
        } else {
            let mut format = self.source_format;
            ui.horizontal_wrapped(|ui| {
                ui.label("File format");
                for (value, label) in [
                    (crate::legacy_import::SourceFormat::Json, "Original JSON"),
                    (
                        crate::legacy_import::SourceFormat::Properties,
                        "Legacy properties",
                    ),
                ] {
                    if ui
                        .add_enabled(!self.busy(), egui::RadioButton::new(format == value, label))
                        .clicked()
                    {
                        format = value;
                    }
                }
            });
            if format != self.source_format {
                self.source_format = format;
                self.preview = None;
            }
            let label = ui.label("Source file path");
            if ui
                .add_enabled(
                    !self.busy(),
                    egui::TextEdit::singleline(&mut self.path).desired_width(f32::INFINITY),
                )
                .labelled_by(label.id)
                .changed()
            {
                // Confirmation always refers to the source visibly inspected above.
                self.preview = None;
            }
        }
        let mut confirm = false;
        if let Some(preview) = &self.preview {
            let source = &preview.candidate;
            ui.label(format!(
                "{} servers · {} selected projects",
                source.configuration.servers().len(),
                source
                    .configuration
                    .servers()
                    .values()
                    .map(|s| s.selected.len())
                    .sum::<usize>()
            ));
            ui.label(format!(
                "{} controller credentials · {} project tokens/causes",
                source.credentials.len(),
                source.build_options.len()
            ));
            for (url, server) in source.configuration.servers() {
                ui.group(|ui| {
                    ui.label(&server.display_name);
                    ui.label(url);
                    ui.label(format!("{} selected projects", server.selected.len()));
                });
            }
            ui.heading("Source preferences");
            ui.label(format!(
                "Refresh interval: {} seconds",
                source.configuration.refresh_interval_seconds()
            ));
            ui.label(format!(
                "Automatic update checks: {}",
                on_off(source.configuration.automatic_update_checks())
            ));
            ui.label(format!(
                "Project display names: {}",
                on_off(source.configuration.show_project_display_names())
            ));
            ui.label(format!(
                "Status window icon: {}",
                on_off(source.configuration.status_window_icon())
            ));
            ui.label(format!(
                "Treat unstable builds as failed: {}",
                on_off(
                    source
                        .configuration
                        .notifications()
                        .treat_unstable_as_failed
                )
            ));
            let delivery = source.configuration.delivery();
            ui.label(format!(
                "Desktop alerts: {} · Sound: {}",
                on_off(delivery.enabled),
                on_off(delivery.sound)
            ));
            ui.label(format!(
                "Custom WAV choices: {}",
                source.configuration.custom_sounds().len()
            ));
            ui.heading("Compatibility review");
            if source.notices.is_empty() {
                ui.label("No compatibility differences reported.");
            }
            for notice in &source.notices {
                ui.label(notice_text(notice));
            }
            ui.checkbox(
                &mut self.choices.secrets,
                "Import credentials and project build tokens",
            );
            ui.checkbox(
                &mut self.choices.preferences,
                "Replace the preferences shown above",
            );
            ui.label("Only new server addresses can be added. Existing credential entries are kept, never replaced. Build activity preferences stay unchanged.");
            ui.label("If a later step fails, credentials already saved remain in the vault for retry. Settings and credentials cannot be committed atomically together. Source files are never changed.");
            confirm = ui.button("Confirm import").clicked();
        }
        if self.busy() && !self.committing {
            ui.label("Inspecting source in the background…");
        }
        if let Some(error) = self.error {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        if let Some(receipt) = self.receipt {
            ui.label(if self.succeeded {
                "Import completed."
            } else {
                "Import did not complete. Saved entries remain available for retry."
            });
            ui.label(format!(
                "New secrets stored: {} · Existing entries kept: {}",
                receipt.stored, receipt.kept
            ));
        }
        confirm
    }
}
fn on_off(enabled: bool) -> &'static str {
    if enabled { "On" } else { "Off" }
}
fn notice_text(notice: &ImportNotice) -> String {
    match notice {
        ImportNotice::CertificateValidationRequired(url)=>format!("Certificate bypass is not imported. Normal TLS validation applies to {url}"),
        ImportNotice::CustomSounds=>"Invalid custom WAV paths were skipped.".into(),
        ImportNotice::SoundRequiresDesktopAlerts=>"Sound-only delivery has no saved WAV choice. System sounds require desktop alerts.".into(),
        ImportNotice::LegacyPropertyOverrides(count)=>format!("Repeated legacy properties: {count}. Last definitions are used."),
        ImportNotice::IgnoredLegacyProperties(count)=>format!("Unrecognized legacy properties: {count}. These values are not imported."),
        ImportNotice::Acknowledgements=>"Saved acknowledgements are not imported. Acknowledge projects explicitly after import to save suppression.".into(),
    }
}
impl ControllerSettings {
    pub fn start_import(&mut self) -> bool {
        if self.authentication.busy()
            || self.import.busy()
            || self.import.committing()
            || self.import.preview.is_none()
        {
            return false;
        }
        let path = self.store.suspend();
        self.authentication.clear_draft();
        self.cancel_remove();
        self.reset_projects();
        self.import.start(path)
    }
    pub fn poll_import(&mut self) -> bool {
        if let Some(store) = self.import.poll() {
            let changed = store.config() != self.store.config();
            if store.config().custom_sounds() != self.store.config().custom_sounds() {
                self.sound_draft = None;
            }
            self.store = store;
            self.refresh_interval = self.configuration().refresh_interval_seconds().to_string();
            self.new_server();
            return changed;
        }
        false
    }
    pub fn inspect_import(&mut self) -> bool {
        self.import.inspect(self.configuration().clone())
    }
    pub(super) fn import_panel(&mut self, ui: &mut egui::Ui) -> bool {
        if self.import.opened || self.import.committing() {
            let confirm = self.import.show(ui);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !self.import.busy() && !self.import.committing(),
                        egui::Button::new("Inspect file"),
                    )
                    .clicked()
                {
                    self.inspect_import();
                }
                if ui
                    .add_enabled(
                        !self.import.committing(),
                        egui::Button::new("Cancel import"),
                    )
                    .clicked()
                {
                    self.import.cancel();
                }
            });
            if confirm {
                self.start_import();
            }
            true
        } else {
            if ui.button("Import original settings…").clicked() {
                self.import.opened = true;
            }
            false
        }
    }
}
impl Drop for ImportUi {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            let _ = task.join();
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/support/import_lifecycle.rs"]
mod tests;
