use super::*;

impl Desktop {
    pub(super) fn theme_checkbox(&mut self, ui: &mut egui::Ui) {
        let mut draft = self.dark;
        if !ui.checkbox(&mut draft, "Dark theme").changed() {
            return;
        }
        if let Some(settings) = &mut self.settings {
            match settings.set_dark_theme(draft) {
                Ok(changed) => {
                    self.theme_error = false;
                    if changed {
                        self.settings_changed(ui.ctx());
                    } else {
                        self.dark = draft;
                    }
                }
                Err(_) => self.theme_error = true,
            }
        } else {
            self.theme_error = false;
            self.dark = draft;
        }
    }
}
