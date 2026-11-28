use crate::alerts::{AlertMessage, AlertService};
use eframe::egui;
pub(super) fn show(
    service: Option<&mut AlertService>,
    ui: &mut egui::Ui,
    sound: bool,
    wav_path: &mut String,
) {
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
    ui.horizontal_wrapped(|ui| {
        let label = ui.label("WAV file path");
        if ui
            .add_enabled(
                !service.management_pending(),
                egui::TextEdit::singleline(wav_path),
            )
            .labelled_by(label.id)
            .changed()
        {
            service.preview_result = None;
        }
        if ui
            .add_enabled(
                !service.management_pending(),
                egui::Button::new("Preview WAV"),
            )
            .clicked()
        {
            let _ = service.preview(wav_path.as_str().into());
        }
    });
    if let Some(result) = service.preview_result {
        match result {
            Ok(()) => {
                ui.label("WAV preview finished.");
            }
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.to_string());
            }
        }
    }
}
