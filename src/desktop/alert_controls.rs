use crate::alerts::{AlertMessage, AlertService};
use eframe::egui;
pub(super) fn show(service: Option<&mut AlertService>, ui: &mut egui::Ui, sound: bool) {
    let Some(service) = service else {
        ui.label("Desktop alert service unavailable.");
        return;
    };
    ui.label(service.permission.label());
    ui.label("Allow requests OS permission; a successful request does not guarantee a visible alert. Use system notification settings if permission is denied.");
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !service.management_pending(),
                egui::Button::new("Check notification permission"),
            )
            .clicked()
        {
            let _ = service.check();
        }
        if ui
            .add_enabled(
                !service.management_pending(),
                egui::Button::new("Allow notifications"),
            )
            .clicked()
        {
            let _ = service.allow();
        }
        if ui.button("Send test alert").clicked() {
            let _ = service.submit(AlertMessage::test(sound));
        }
    });
}
