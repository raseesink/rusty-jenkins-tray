use super::{ControllerSettings, SettingsError};
use crate::config::ControllerCertificate;
use eframe::egui;

#[derive(Default)]
pub(super) enum Editor {
    #[default]
    Closed,
    Input(String),
    Review(ControllerCertificate),
    Remove,
}

impl ControllerSettings {
    pub(super) fn certificate_panel(&mut self, ui: &mut egui::Ui, available: bool) -> bool {
        let Some(address) = self
            .original
            .clone()
            .filter(|address| address.starts_with("https://") && address == self.url.trim())
        else {
            return false;
        };
        ui.separator();
        ui.label("HTTPS trust");
        let current = self.configuration().controller_certificate(&address);
        if let Some(certificate) = current {
            ui.label("Saved CA SHA-256 fingerprint");
            ui.monospace(certificate.fingerprint());
        }
        let replacing = current.is_some();
        let commit = ui
            .add_enabled_ui(available, |ui| {
                match &mut self.certificate {
                    Editor::Closed => {
                        let label = if replacing {
                            "Replace CA certificate"
                        } else {
                            "Add CA certificate"
                        };
                        if ui.button(label).clicked() {
                            self.certificate = Editor::Input(String::new());
                            self.error = None;
                        }
                        if replacing && ui.button("Remove CA certificate").clicked() {
                            self.certificate = Editor::Remove;
                            self.error = None;
                        }
                    }
                    Editor::Input(pem) => {
                        let label = ui.label("Public CA certificate (PEM)");
                        ui.add(egui::TextEdit::multiline(pem).desired_rows(4))
                            .labelled_by(label.id);
                        if ui.button("Review certificate").clicked() {
                            match ControllerCertificate::from_pem(pem) {
                                Ok(certificate) => {
                                    self.certificate = Editor::Review(certificate);
                                    self.error = None;
                                }
                                Err(error) => {
                                    self.error = Some(SettingsError::Configuration(error))
                                }
                            }
                        }
                    }
                    Editor::Review(certificate) => {
                        ui.label(
                            "Verify this SHA-256 fingerprint with your Jenkins administrator.",
                        );
                        ui.monospace(certificate.fingerprint());
                        if ui.button("Save CA certificate").clicked() {
                            return Some(Some(certificate.clone()));
                        }
                    }
                    Editor::Remove => {
                        ui.label("Restore platform certificate trust for this server?");
                        if ui.button("Confirm CA removal").clicked() {
                            return Some(None);
                        }
                    }
                }
                if !matches!(self.certificate, Editor::Closed)
                    && ui.button("Cancel certificate edit").clicked()
                {
                    self.certificate = Editor::Closed;
                    self.error = None;
                }
                None
            })
            .inner;
        if let Some(certificate) = commit {
            match self
                .store
                .update(|config| config.set_controller_certificate(&address, certificate))
            {
                Ok(()) => {
                    self.certificate = Editor::Closed;
                    self.error = None;
                    self.reload_projects();
                    return true;
                }
                Err(error) => self.error = Some(SettingsError::Configuration(error)),
            }
        }
        false
    }
}
