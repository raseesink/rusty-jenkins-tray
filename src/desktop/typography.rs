//! Embedded UI faces; retain egui's symbol and monospace fallback fonts.
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, RichText, TextStyle};

const REGULAR: &str = "Source Sans 3 Regular";
const SEMIBOLD: &str = "Source Sans 3 Semibold";
pub(super) const LICENSE: &str = include_str!("../../assets/fonts/source-sans-3/LICENSE.md");

fn semibold() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}
fn ready(ctx: &egui::Context) -> bool {
    ctx.fonts(|fonts| fonts.definitions().families.contains_key(&semibold()))
}
pub(super) fn prepare(ctx: &egui::Context) -> FontFamily {
    if !ready(ctx) {
        let mut fonts = FontDefinitions::default();
        for (name, bytes) in [
            (
                REGULAR,
                include_bytes!("../../assets/fonts/source-sans-3/SourceSans3-Regular.ttf")
                    .as_slice(),
            ),
            (
                SEMIBOLD,
                include_bytes!("../../assets/fonts/source-sans-3/SourceSans3-Semibold.ttf")
                    .as_slice(),
            ),
        ] {
            fonts
                .font_data
                .insert(name.into(), FontData::from_static(bytes).into());
        }
        let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
        proportional.insert(0, REGULAR.into());
        let mut heading = proportional.clone();
        heading.insert(0, SEMIBOLD.into());
        fonts.families.insert(semibold(), heading);
        ctx.set_fonts(fonts);
    }
    if ready(ctx) {
        semibold()
    } else {
        // A host may already have laid out text this pass. The next pass applies fonts.
        ctx.request_repaint();
        FontFamily::Proportional
    }
}

pub(super) fn heading(ui: &egui::Ui, text: &str, size: f32) -> RichText {
    RichText::new(text)
        .font(FontId::new(
            size,
            TextStyle::Heading.resolve(ui.style()).family,
        ))
        .strong()
}
