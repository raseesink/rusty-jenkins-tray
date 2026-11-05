use super::*;

impl ControllerSettings {
    pub(super) fn refresh_preferences(&mut self, ui: &mut egui::Ui) -> bool {
        ui.separator();
        ui.heading("Automatic refresh");
        ui.label("Wait this many seconds after a refresh completes (1–1000000).");
        let label = ui.label("Refresh interval (seconds)");
        ui.text_edit_singleline(&mut self.refresh_interval)
            .labelled_by(label.id);
        let mut saved = false;
        if ui.button("Save refresh interval").clicked() {
            let result = self
                .refresh_interval
                .trim()
                .parse::<u64>()
                .map_err(|_| ConfigError::InvalidRefreshInterval)
                .and_then(|seconds| {
                    if seconds == self.configuration().refresh_interval_seconds() {
                        return Ok(false);
                    }
                    self.store
                        .update(|c| c.set_refresh_interval_seconds(seconds))?;
                    Ok(true)
                });
            match result {
                Ok(changed) => {
                    self.refresh_error = None;
                    saved = changed;
                }
                Err(error) => self.refresh_error = Some(error),
            }
        }
        if let Some(error) = self.refresh_error {
            ui.colored_label(
                egui::Color32::from_rgb(220, 60, 60),
                SettingsError::Configuration(error).to_string(),
            );
        }
        saved
    }
}
