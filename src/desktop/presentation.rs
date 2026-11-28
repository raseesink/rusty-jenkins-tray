//! Shared desktop surfaces and standard egui control styling.
use crate::{BuildStatus, tray};
use eframe::egui::{self, Color32, RichText, Stroke};

pub(super) fn apply(ui: &mut egui::Ui, dark: bool) {
    let ctx = ui.ctx();
    let semibold = super::typography::prepare(ctx);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            for (role, font) in [
                (egui::TextStyle::Body, egui::FontId::proportional(16.0)),
                (egui::TextStyle::Small, egui::FontId::proportional(14.0)),
                (
                    egui::TextStyle::Button,
                    egui::FontId::new(15.5, semibold.clone()),
                ),
                (
                    egui::TextStyle::Heading,
                    egui::FontId::new(21.0, semibold.clone()),
                ),
                (egui::TextStyle::Monospace, egui::FontId::monospace(14.5)),
            ] {
                style.text_styles.insert(role, font);
            }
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

pub(super) fn status_badge(ui: &mut egui::Ui, status: BuildStatus, dark: bool) -> egui::Response {
    let foreground = super::status_color(status.result, dark);
    let background = badge_fill(ui.visuals().faint_bg_color, foreground);
    let text = tray::status_text(status);
    let galley =
        ui.painter()
            .layout_no_wrap(text, egui::TextStyle::Body.resolve(ui.style()), foreground);
    let padding = egui::Margin::symmetric(8, 3);
    ui.allocate_ui_with_layout(
        galley.size() + padding.sum(),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            egui::Frame::new()
                .fill(background)
                .corner_radius(7)
                .inner_margin(padding)
                .show(ui, |ui| ui.add(egui::Label::new(galley)))
                .response
        },
    )
    .inner
}

fn badge_fill(surface: Color32, foreground: Color32) -> Color32 {
    surface.lerp_to_gamma(foreground, 0.08)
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
    fn typography_uses_readable_sizes_and_a_distinct_weight_in_both_themes() {
        let ctx = egui::Context::default();
        for dark in [false, true, false] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                apply(ui, dark);
                let style = ui.style();
                let body = &style.text_styles[&egui::TextStyle::Body];
                let small = &style.text_styles[&egui::TextStyle::Small];
                let heading = &style.text_styles[&egui::TextStyle::Heading];
                let button = &style.text_styles[&egui::TextStyle::Button];
                assert!(body.size >= 16.0, "body text is too small: {}", body.size);
                assert!(small.size >= 14.0);
                assert!(button.size >= 15.0);
                assert!(heading.size > body.size);
                assert_ne!(
                    heading.family, body.family,
                    "headings need an actual heavier face"
                );
                assert_eq!(button.family, heading.family);
                ui.label("München / проект / δοκιμή → #42");
                ui.heading("Production CI");
                ui.button("Refresh").clicked();
            });
            output.textures_delta.clear();
        }
    }

    #[test]
    fn embedded_fonts_keep_fallbacks_and_deferred_host_initialization_safe() {
        let ctx = egui::Context::default();
        let fallback = egui::FontDefinitions::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.label("Text drawn by the host before the desktop");
            apply(ui, false);
            assert_eq!(
                ui.style().text_styles[&egui::TextStyle::Heading].family,
                egui::FontFamily::Proportional
            );
            ui.heading("Safe first pass");
        });
        output.textures_delta.clear();
        let mut previous = None;
        for dark in [false, true, false] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                apply(ui, dark);
                let heading = ui.style().text_styles[&egui::TextStyle::Heading]
                    .family
                    .clone();
                assert_ne!(heading, egui::FontFamily::Proportional);
                ctx.fonts_mut(|fonts| {
                    let definitions = fonts.definitions();
                    let body_chain = &definitions.families[&egui::FontFamily::Proportional];
                    assert!(
                        body_chain.ends_with(&fallback.families[&egui::FontFamily::Proportional])
                    );
                    assert_eq!(
                        definitions.families[&egui::FontFamily::Monospace],
                        fallback.families[&egui::FontFamily::Monospace]
                    );
                    let regular = definitions.font_data[&body_chain[0]].clone();
                    let heavier = &definitions.font_data[&definitions.families[&heading][0]];
                    assert_ne!(regular.bytes(), heavier.bytes());
                    if let Some(previous) = &previous {
                        assert!(std::sync::Arc::ptr_eq(previous, &regular));
                    }
                    previous = Some(regular);
                    for glyph in "München проект δοκιμή → #42".chars() {
                        assert!(
                            fonts.has_glyph(&egui::FontId::proportional(16.0), glyph),
                            "missing body glyph {glyph}"
                        );
                        assert!(
                            fonts.has_glyph(&egui::FontId::new(21.0, heading.clone()), glyph),
                            "missing heading glyph {glyph}"
                        );
                    }
                });
                ui.label("Stable next pass");
            });
            output.textures_delta.clear();
        }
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
                for result in [
                    BuildResult::Unknown,
                    BuildResult::Disabled,
                    BuildResult::Aborted,
                    BuildResult::Successful,
                    BuildResult::Indeterminate,
                    BuildResult::Unstable,
                    BuildResult::Failed,
                ] {
                    let foreground = status_color(result, dark);
                    let badge = badge_fill(v.faint_bg_color, foreground);
                    assert_ne!(badge, v.faint_bg_color);
                    readable(foreground, badge);
                }
                readable(Color32::WHITE, Color32::from_rgb(25, 105, 92));
            });
            output.textures_delta.clear();
        }
    }
}
