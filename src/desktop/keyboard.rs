//! Monitor shortcuts collect intent before widgets and dispatch after navigation.
use super::Desktop;
use eframe::egui::{self, Event, Key, Modifiers};

pub(super) const SEARCH_ID: &str = "monitor_search";
#[derive(Default)]
pub(super) struct Intent {
    pub refresh: bool,
    pub find: bool,
    pub clear: bool,
}
impl Desktop {
    pub(super) fn keyboard_allowed(&self, ctx: &egui::Context) -> bool {
        self.visible
            && ctx.input(|input| input.focused)
            && !self.quitting
            && !self.settings_open
            && !self.about_open
            && self.abort_confirmation.is_none()
            && self.queue_confirmation.is_none()
            && self
                .builds
                .as_ref()
                .is_none_or(|builds| !builds.options.open)
    }
}
pub(super) fn collect(ctx: &egui::Context) -> Intent {
    // egui processes Escape focus release before application rendering.
    let search_focused =
        ctx.memory(|memory| memory.had_focus_last_frame(egui::Id::unique(SEARCH_ID)));
    let mut intent = Intent::default();
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            let Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            // `command` is supplied by the platform adapter. Do not accept an
            // additional Control modifier alongside macOS Command.
            let primary = modifiers.command
                && !modifiers.alt
                && !modifiers.shift
                && !(modifiers.ctrl && modifiers.mac_cmd);
            match key {
                Key::F5 if *modifiers == Modifiers::NONE => intent.refresh = true,
                Key::R if primary => intent.refresh = true,
                Key::F if primary => intent.find = true,
                Key::Escape if *modifiers == Modifiers::NONE && search_focused => {
                    intent.clear = true
                }
                _ => return true,
            }
            false
        });
    });
    intent
}
