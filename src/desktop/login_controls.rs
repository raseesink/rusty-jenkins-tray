use crate::login::{Command, Error, Service, Status, Target};
use eframe::egui;
pub struct Panel {
    pub service: Option<Service>,
    unavailable: Option<Error>,
    replacement: Option<Target>,
}
impl Panel {
    pub fn new(service: Result<Service, Error>) -> Self {
        match service {
            Ok(s) => Self {
                service: Some(s),
                unavailable: None,
                replacement: None,
            },
            Err(e) => Self {
                service: None,
                unavailable: Some(e),
                replacement: None,
            },
        }
    }
    pub fn dismiss(&mut self) {
        self.replacement = None;
    }
    pub fn error(&self) -> Option<Error> {
        self.service.as_ref().and_then(|s| s.error)
    }
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.heading("Start at login");
        let Some(service) = &mut self.service else {
            ui.label(self.unavailable.unwrap_or(Error::Unavailable).to_string());
            return;
        };
        ui.label(service.status.label());
        ui.label("Changes apply at your next login. System startup settings can prevent launch; the current monitor will keep running.");
        ui.label(format!("App: {}", service.target().executable()));
        ui.label(format!("Settings: {}", service.target().configuration()));
        let ready = service.available();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(ready, egui::Button::new("Check login launch"))
                .clicked()
            {
                let _ = service.request(Command::Check);
            }
            if ui
                .add_enabled(
                    ready && service.status == Status::Missing,
                    egui::Button::new("Enable login launch"),
                )
                .clicked()
            {
                let _ = service.request(Command::Enable);
            }
            if ui
                .add_enabled(
                    ready && service.status == Status::Current,
                    egui::Button::new("Disable login launch"),
                )
                .clicked()
            {
                let _ = service.request(Command::Disable);
            }
            if ui
                .add_enabled(
                    ready && service.status == Status::Other,
                    egui::Button::new("Replace login launch"),
                )
                .clicked()
            {
                self.replacement = service.previous();
            }
        });
        if service.busy() {
            ui.label("Updating login launch…");
        }
        if let Some(old) = self.replacement.clone() {
            ui.group(|ui| {
                ui.label("Replace the previous login launch with this app and settings?");
                ui.label(format!("Previous app: {}", old.executable()));
                ui.label(format!("Previous settings: {}", old.configuration()));
                let eligible = ready
                    && service.status == Status::Other
                    && service.previous().as_ref() == Some(&old);
                let confirm = ui
                    .add_enabled(eligible, egui::Button::new("Confirm login replacement"))
                    .clicked();
                let cancel = ui.button("Keep existing login launch").clicked();
                if cancel {
                    self.replacement = None;
                } else if confirm {
                    self.replacement = None;
                    let _ = service.request(Command::Replace);
                }
            });
        }
        if let Some(error) = service.error {
            ui.colored_label(egui::Color32::from_rgb(220, 60, 60), error.to_string());
        }
    }
}
