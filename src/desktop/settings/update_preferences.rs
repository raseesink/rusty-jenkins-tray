use super::*;

impl ControllerSettings {
    pub fn set_automatic_update_checks(&mut self, enabled: bool) -> Result<bool, ConfigError> {
        if self.configuration().automatic_update_checks() == enabled {
            self.update_error = None;
            return Ok(false);
        }
        self.store.update(|c| {
            c.set_automatic_update_checks(enabled);
            Ok(())
        })?;
        self.update_error = None;
        Ok(true)
    }
    pub(super) fn update_preferences(&mut self, ui: &mut egui::Ui) -> bool {
        ui.separator();
        ui.heading("Application updates");
        let mut enabled = self.configuration().automatic_update_checks();
        let mut saved = false;
        if ui
            .checkbox(&mut enabled, "Automatically check for updates")
            .changed()
        {
            match self.set_automatic_update_checks(enabled) {
                Ok(changed) => saved = changed,
                Err(error) => self.update_error = Some(error),
            }
        }
        ui.label("Configured builds check at startup and hourly when enabled. Manual checks remain available.");
        ui.label(
            "Disabling does not cancel a check already in progress. Changes save immediately.",
        );
        if let Some(error) = self.update_error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                SettingsError::Configuration(error).to_string(),
            );
        }
        saved
    }
}
