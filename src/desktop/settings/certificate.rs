use super::{ControllerSettings, SettingsError};
use crate::config::{ControllerCertificate, MAX_CONTROLLER_CERTIFICATE_PEM_BYTES};
use eframe::egui;

pub(super) enum Editor {
    Input(String),
    Review(ControllerCertificate),
    Remove,
}

enum Decision {
    Keep,
    Close,
    Commit(Option<ControllerCertificate>),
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
            ui.add(
                egui::Label::new(egui::RichText::new(certificate.fingerprint()).monospace()).wrap(),
            );
        }
        let replacing = current.is_some();
        let Some(editor) = &mut self.certificate else {
            ui.horizontal_wrapped(|ui| {
                let label = if replacing {
                    "Replace CA certificate"
                } else {
                    "Add CA certificate"
                };
                if ui
                    .add_enabled(available, egui::Button::new(label))
                    .clicked()
                {
                    self.certificate = Some(Editor::Input(String::new()));
                    self.error = None;
                }
                if replacing
                    && ui
                        .add_enabled(available, egui::Button::new("Remove CA certificate"))
                        .clicked()
                {
                    self.certificate = Some(Editor::Remove);
                    self.error = None;
                }
            });
            return false;
        };
        let modal =
            egui::Modal::new(egui::Id::unique("controller-certificate")).show(ui.ctx(), |ui| {
                ui.set_width(420.0);
                ui.heading("Jenkins CA certificate");
                ui.label(&address);
                ui.add_space(8.0);
                match editor {
                    Editor::Input(pem) => {
                        let label = ui.label("Public CA certificate (PEM)");
                        egui::ScrollArea::vertical()
                            .id_salt("controller-ca-pem")
                            .max_height(108.0)
                            .show(ui, |ui| {
                                // Keep one extra character so oversized pastes are rejected.
                                ui.add(
                                    egui::TextEdit::multiline(pem)
                                        .desired_rows(4)
                                        .desired_width(f32::INFINITY)
                                        .char_limit(MAX_CONTROLLER_CERTIFICATE_PEM_BYTES + 1),
                                )
                                .labelled_by(label.id);
                            });
                        if ui.button("Review certificate").clicked() {
                            match ControllerCertificate::from_pem(pem) {
                                Ok(certificate) => {
                                    *editor = Editor::Review(certificate);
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
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(certificate.fingerprint()).monospace(),
                            )
                            .wrap(),
                        );
                        if ui.button("Save CA certificate").clicked() {
                            return Decision::Commit(Some(certificate.clone()));
                        }
                    }
                    Editor::Remove => {
                        ui.label("Restore platform certificate trust for this server?");
                        if ui.button("Confirm CA removal").clicked() {
                            return Decision::Commit(None);
                        }
                    }
                }
                if ui.button("Cancel certificate edit").clicked() {
                    return Decision::Close;
                }
                if let Some(error) = self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error.to_string());
                }
                Decision::Keep
            });
        if modal.should_close() || matches!(modal.inner, Decision::Close) {
            self.certificate = None;
            self.error = None;
            return false;
        }
        if let Decision::Commit(certificate) = modal.inner {
            match self
                .store
                .update(|config| config.set_controller_certificate(&address, certificate))
            {
                Ok(()) => {
                    self.certificate = None;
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
