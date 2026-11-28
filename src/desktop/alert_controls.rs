use crate::{
    alerts::{AlertMessage, AlertService},
    config::Configuration,
    notifications::{Notification, NotificationKind},
};
use eframe::egui;

pub(super) fn submit_events(
    service: &mut AlertService,
    configuration: &Configuration,
    events: &[Notification],
) {
    let delivery = configuration.delivery();
    let custom_sound = if delivery.sound {
        configuration.custom_sound_for(events)
    } else {
        None
    };
    if let Some(path) = custom_sound {
        let _ = service.submit_sound(path.into());
    }
    if !delivery.enabled {
        return;
    }
    let sound = delivery.sound && custom_sound.is_none();
    let label = |event: &Notification| {
        configuration
            .servers()
            .get(&event.key.controller)
            .map(|server| server.display_name.as_str())
            .unwrap_or("Jenkins")
    };
    let is_regression = |event: &&Notification| event.kind == NotificationKind::Regressed;
    let mut regressions = events.iter().filter(is_regression);
    let grouped = regressions.next().zip(regressions.next());
    if let Some((first, second)) = grouped {
        let message = AlertMessage::regression_summary(
            [(first, label(first)), (second, label(second))],
            regressions.count(),
            sound,
        );
        let _ = service.submit(message);
    }
    for event in events {
        if grouped.is_some() && is_regression(&event) {
            continue;
        }
        let _ = service.submit(AlertMessage::from_event(event, label(event), sound));
    }
}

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
