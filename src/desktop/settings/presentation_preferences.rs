use super::*;
impl ControllerSettings {
    pub(in crate::desktop) fn set_monitor_layout(
        &mut self,
        layout: crate::config::MonitorLayout,
    ) -> Result<(), ConfigError> {
        if self.configuration().monitor_layout() == layout {
            return Ok(());
        }
        self.store.update(|configuration| {
            configuration.set_monitor_layout(layout);
            Ok(())
        })
    }

    pub fn set_dark_theme(&mut self, enabled: bool) -> Result<bool, ConfigError> {
        if self.configuration().dark_theme() == enabled {
            return Ok(false);
        }
        self.store.update(|c| {
            c.set_dark_theme(enabled);
            Ok(())
        })?;
        Ok(true)
    }
    pub fn set_status_window_icon(&mut self, enabled: bool) -> Result<bool, ConfigError> {
        if self.configuration().status_window_icon() == enabled {
            self.presentation_error = None;
            return Ok(false);
        }
        self.store.update(|c| {
            c.set_status_window_icon(enabled);
            Ok(())
        })?;
        self.presentation_error = None;
        Ok(true)
    }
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
        let mut status_icon = self.configuration().status_window_icon();
        if ui
            .checkbox(&mut status_icon, "Show build status in window icon")
            .changed()
        {
            match self.set_status_window_icon(status_icon) {
                Ok(saved) => changed |= saved,
                Err(error) => self.presentation_error = Some(error),
            }
        }
        ui.label("Applies to window/taskbar icons where supported; the macOS Dock icon stays unchanged. The tray always shows status.");
        if let Some(error) = self.presentation_error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                SettingsError::Configuration(error).to_string(),
            );
        }
        changed
    }
}
