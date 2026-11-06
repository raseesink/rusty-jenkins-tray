//! Shared desktop surfaces and standard egui control styling.
use eframe::egui::{self, Color32, RichText, Stroke};

pub(super) fn apply(ui: &mut egui::Ui, dark: bool) {
    let ctx = ui.ctx();
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let (page, surface, field, text, muted, border, hover, accent) = match theme {
                egui::Theme::Light => (
                    [231, 229, 222],
                    [245, 244, 239],
                    [250, 249, 245],
                    [38, 51, 53],
                    [88, 102, 102],
                    [185, 194, 187],
                    [218, 232, 225],
                    [25, 105, 92],
                ),
                egui::Theme::Dark => (
                    [24, 32, 38],
                    [33, 44, 51],
                    [20, 29, 35],
                    [226, 235, 232],
                    [163, 182, 181],
                    [74, 96, 100],
                    [44, 68, 71],
                    [99, 207, 180],
                ),
            };
            let color = |rgb: [u8; 3]| Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            let visuals = &mut style.visuals;
            visuals.panel_fill = color(page);
            visuals.window_fill = color(surface);
            visuals.faint_bg_color = color(surface);
            visuals.extreme_bg_color = color(field);
            visuals.text_edit_bg_color = Some(color(field));
            visuals.weak_text_color = Some(color(muted));
            visuals.hyperlink_color = color(accent);
            visuals.selection.bg_fill = color(hover);
            visuals.selection.stroke = Stroke::new(1.5, color(accent));
            visuals.window_stroke = Stroke::new(1.0, color(border));
            visuals.error_fg_color = match theme {
                egui::Theme::Light => Color32::from_rgb(171, 45, 60),
                egui::Theme::Dark => Color32::from_rgb(255, 145, 155),
            };
            for widget in [
                &mut visuals.widgets.noninteractive,
                &mut visuals.widgets.inactive,
                &mut visuals.widgets.hovered,
                &mut visuals.widgets.active,
                &mut visuals.widgets.open,
            ] {
                widget.bg_fill = color(surface);
                widget.weak_bg_fill = color(surface);
                widget.bg_stroke = Stroke::new(1.0, color(border));
                widget.fg_stroke = Stroke::new(1.0, color(text));
                widget.corner_radius = egui::CornerRadius::same(7);
            }
            visuals.widgets.hovered.bg_fill = color(hover);
            visuals.widgets.hovered.weak_bg_fill = color(hover);
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, color(accent));
            visuals.widgets.active.bg_fill = color(hover);
            visuals.widgets.active.weak_bg_fill = color(hover);
            visuals.widgets.active.bg_stroke = Stroke::new(1.5, color(accent));
            style.spacing.button_padding = egui::vec2(12.0, 6.0);
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.interact_size.y = 28.0;
        });
    }
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ui.set_style(ctx.style_of(ctx.theme()));
}

pub(super) fn refresh(ui: &mut egui::Ui) -> egui::Response {
    let response = ui.add(
        egui::Button::new(RichText::new("Refresh").color(Color32::WHITE).strong())
            .fill(Color32::from_rgb(25, 105, 92)),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            9,
            Stroke::new(2.0, ui.visuals().text_color()),
            egui::StrokeKind::Outside,
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BuildResult, desktop::status_color};

    fn luminance(color: Color32) -> f64 {
        let channel = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }

    fn readable(foreground: Color32, background: Color32) {
        let a = luminance(foreground);
        let b = luminance(background);
        let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
        assert!(
            ratio >= 4.5,
            "contrast {ratio:.2}: {foreground:?} on {background:?}"
        );
    }

    #[test]
    fn both_themes_keep_text_status_and_primary_action_readable() {
        let ctx = egui::Context::default();
        for dark in [false, true] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                apply(ui, dark);
                let v = ui.visuals();
                assert_ne!(v.panel_fill, v.faint_bg_color);
                for background in [v.panel_fill, v.faint_bg_color, v.text_edit_bg_color()] {
                    for foreground in [v.text_color(), v.weak_text_color(), v.error_fg_color] {
                        readable(foreground, background);
                    }
                    for result in [
                        BuildResult::Unknown,
                        BuildResult::Successful,
                        BuildResult::Unstable,
                        BuildResult::Failed,
                    ] {
                        readable(status_color(result, dark), background);
                    }
                }
                readable(Color32::WHITE, Color32::from_rgb(25, 105, 92));
            });
            output.textures_delta.clear();
        }
    }
}
