use super::*;
use crate::alerts::SoundKind;
use crate::notifications::{NotificationKind, NotificationSettings};
impl ControllerSettings {
    pub fn set_notifications(
        &mut self,
        settings: NotificationSettings,
    ) -> Result<bool, ConfigError> {
        self.store.update(|configuration| {
            configuration.set_notifications(settings);
            Ok(())
        })?;
        self.notification_error = None;
        Ok(true)
    }
    pub(super) fn notification_preferences(&mut self, ui: &mut egui::Ui) -> bool {
        ui.separator();
        ui.heading("Build activity");
        ui.label("Choose which events appear in the activity log.");
        let mut candidate = self.configuration().notifications().clone();
        let mut changed = ui
            .checkbox(&mut candidate.enabled, "Record build activity")
            .changed();
        ui.add_enabled_ui(candidate.enabled, |ui| {
            changed |= ui
                .checkbox(
                    &mut candidate.treat_unstable_as_failed,
                    "Treat unstable builds as failed for notifications",
                )
                .changed();
            for kind in NotificationKind::ALL {
                let mut enabled = !candidate.muted.contains(&kind);
                if ui.checkbox(&mut enabled, kind.label()).changed() {
                    changed = true;
                    if enabled {
                        candidate.muted.remove(&kind);
                    } else {
                        candidate.muted.insert(kind);
                    }
                }
            }
        });
        let mut saved = false;
        if changed {
            match self.set_notifications(candidate) {
                Ok(committed) => saved = committed,
                Err(error) => self.notification_error = Some(error),
            }
        }
        ui.separator();
        ui.heading("Desktop alerts");
        ui.label("Desktop alerts use the enabled build activity filters above. OS permission is also required.");
        let mut delivery = *self.configuration().delivery();
        let mut delivery_changed = ui
            .checkbox(&mut delivery.enabled, "Show desktop alerts")
            .changed();
        delivery_changed |= ui
            .checkbox(&mut delivery.sound, "Play notification sound")
            .changed();
        if delivery_changed {
            match self.store.update(|c| {
                c.set_delivery(delivery);
                Ok(())
            }) {
                Ok(()) => {
                    self.notification_error = None;
                    saved = true;
                }
                Err(error) => self.notification_error = Some(error),
            }
        }
        saved |= egui::CollapsingHeader::new("Custom build sounds")
            .show(ui, |ui| self.custom_sound_preferences(ui))
            .body_returned
            .unwrap_or(false);
        if let Some(error) = self.notification_error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                SettingsError::Configuration(error).to_string(),
            );
        }
        saved
    }

    fn custom_sound_preferences(&mut self, ui: &mut egui::Ui) -> bool {
        let previous = self.sound_kind;
        egui::ComboBox::from_label("Build outcome")
            .selected_text(self.sound_kind.label())
            .show_ui(ui, |ui| {
                for kind in SoundKind::PRIORITY {
                    ui.selectable_value(&mut self.sound_kind, kind, kind.label());
                }
            });
        if self.sound_kind != previous {
            self.sound_draft = None;
            self.notification_error = None;
        }
        let kind = self.sound_kind;
        let saved = self
            .configuration()
            .custom_sounds()
            .get(&kind)
            .cloned()
            .unwrap_or_default();
        let mut candidate = self.sound_draft.take().unwrap_or_else(|| saved.clone());
        let label = ui.label("Custom WAV file");
        ui.text_edit_singleline(&mut candidate)
            .labelled_by(label.id);
        let (save, clear) = ui
            .horizontal_wrapped(|ui| {
                (
                    ui.add_enabled(candidate != saved, egui::Button::new("Save WAV"))
                        .clicked(),
                    ui.add_enabled(!saved.is_empty(), egui::Button::new("Clear WAV"))
                        .clicked(),
                )
            })
            .inner;
        if clear {
            candidate.clear();
        }
        if save || clear {
            match self
                .store
                .update(|settings| settings.set_custom_sound(kind, &candidate))
            {
                Ok(()) => {
                    self.notification_error = None;
                    return true;
                }
                Err(error) => self.notification_error = Some(error),
            }
        }
        if candidate != saved {
            self.sound_draft = Some(candidate);
        }
        false
    }
}
