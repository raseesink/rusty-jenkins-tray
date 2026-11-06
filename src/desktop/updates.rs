use super::*;
use crate::release::service::State;

impl Desktop {
    pub(super) fn show_updates(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.heading("Application updates");
        let message = self.updates.message();
        if matches!(
            self.updates.state(),
            State::Failed(_) | State::ConfigurationError
        ) {
            ui.colored_label(ui.visuals().error_fg_color, message);
        } else {
            ui.label(message);
        }
        if ui
            .add_enabled(
                !self.quitting && self.updates.can_check(),
                egui::Button::new("Check for updates"),
            )
            .clicked()
        {
            self.updates.request();
        }
        ui.label("Configured builds check at startup and hourly. Checks do not download or install updates.");
    }
}
