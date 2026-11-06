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
    ui.add(
        egui::Button::new(RichText::new("Refresh").color(Color32::WHITE).strong())
            .fill(Color32::from_rgb(25, 105, 92))
            .stroke(Stroke::new(1.0, Color32::from_rgb(58, 139, 120))),
    )
}
