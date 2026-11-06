use super::*;
impl ControllerSettings {
    pub fn set_show_project_display_names(&mut self, enabled: bool) -> Result<bool, ConfigError> {
        if self.configuration().show_project_display_names() == enabled {
            self.presentation_error = None;
            return Ok(false);
        }
        self.store.update(|c| {
            c.set_show_project_display_names(enabled);
            Ok(())
        })?;
        self.presentation_error = None;
        Ok(true)
    }
    pub(super) fn presentation_preferences(&mut self, ui: &mut egui::Ui) -> bool {
        ui.separator();
        ui.heading("Presentation");
        let mut enabled = self.configuration().show_project_display_names();
        let mut changed = false;
        if ui
            .checkbox(&mut enabled, "Use Jenkins project display names")
            .changed()
        {
            match self.set_show_project_display_names(enabled) {
                Ok(saved) => changed = saved,
                Err(error) => self.presentation_error = Some(error),
            }
        }
        ui.label("Keep folder context and the raw project path visible. This changes labels only.");
        if let Some(error) = self.presentation_error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                SettingsError::Configuration(error).to_string(),
            );
        }
        changed
    }
}
