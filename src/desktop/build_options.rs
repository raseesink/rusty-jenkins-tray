//! Job-scoped secure metadata editor. Accepted mutations outlive its drafts.
use super::authentication::{
    Command, CommandWorker, CredentialBackend, CredentialUpdate, sensitive_field,
};
use crate::{
    credentials::{BuildOptions, CredentialError, CredentialVault, build_options_identity},
    polling::{JobKey, WorkerError},
};
use eframe::egui;
use std::sync::mpsc::{Receiver, TryRecvError};
use zeroize::{Zeroize, Zeroizing};

impl CredentialBackend<BuildOptions> for CredentialVault {
    fn presence(&mut self, identity: &str) -> Result<bool, CredentialError> {
        self.load_build_options(identity).map(|v| v.is_some())
    }
    fn save(&mut self, identity: &str, value: &BuildOptions) -> Result<(), CredentialError> {
        self.save_build_options(identity, value)
    }
    fn forget(&mut self, identity: &str) -> Result<(), CredentialError> {
        self.delete_build_options(identity)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OptionsError {
    Invalid,
    Storage,
    Worker,
    Busy,
    Unavailable,
}
impl std::fmt::Display for OptionsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
        Self::Invalid => "Enter a token or cause, without control characters (1024 UTF-8 bytes combined maximum).",
        Self::Storage => "Unable to access saved build options. Try again.",
        Self::Worker => "Build options management stopped unexpectedly. Restart the application.",
        Self::Busy => "Wait for the build options change to finish.",
        Self::Unavailable => "Build options are unavailable for this job.",
    })
    }
}
impl std::error::Error for OptionsError {}
#[derive(Default)]
pub struct BuildOptionsEditor {
    pub token: Zeroizing<String>,
    pub cause: Zeroizing<String>,
    pub presence: Option<bool>,
    pub loading: bool,
    pub error: Option<OptionsError>,
    pub open: bool,
    key: Option<JobKey>,
    identity: Option<String>,
    worker: Option<(CommandWorker<BuildOptions>, Receiver<CredentialUpdate>)>,
    expected: Option<u64>,
    pending: Option<u64>,
    forgetting: bool,
    stopped: bool,
}
impl BuildOptionsEditor {
    pub fn available(&self) -> bool {
        self.worker.is_some() && !self.stopped
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn target(&self) -> Option<&JobKey> {
        self.key.as_ref()
    }
    pub fn attach(&mut self, service: (CommandWorker<BuildOptions>, Receiver<CredentialUpdate>)) {
        self.worker = Some(service);
    }
    pub fn bind(&mut self, key: JobKey) -> bool {
        if self.busy() || !self.available() {
            return false;
        }
        let Ok(identity) = build_options_identity(&key.controller, &key.relative_url) else {
            self.error = Some(OptionsError::Unavailable);
            return false;
        };
        self.clear_draft();
        self.key = Some(key);
        self.identity = Some(identity.clone());
        self.presence = None;
        self.expected = None;
        self.error = None;
        self.open = true;
        let (worker, _) = self.worker.as_mut().expect("available service");
        worker.invalidate_reads();
        match worker.request(&identity, Command::Inspect) {
            Ok(id) => {
                self.expected = Some(id);
                self.loading = true;
            }
            Err(_) => {
                self.error = Some(OptionsError::Worker);
                self.loading = false;
            }
        }
        true
    }
    pub fn clear_draft(&mut self) {
        self.token.zeroize();
        self.cause.zeroize();
        self.forgetting = false;
    }
    pub fn close(&mut self) {
        self.clear_draft();
        self.open = false;
    }
    fn submit(&mut self, command: Command<BuildOptions>) -> Result<(), OptionsError> {
        if self.busy() {
            return Err(OptionsError::Busy);
        }
        if !self.available() {
            return Err(OptionsError::Unavailable);
        }
        let identity = self.identity.as_ref().ok_or(OptionsError::Unavailable)?;
        let (worker, _) = self.worker.as_mut().expect("available service");
        let id = worker
            .request(identity, command)
            .map_err(|_| OptionsError::Worker)?;
        self.pending = Some(id);
        self.expected = None;
        self.loading = false;
        self.error = None;
        Ok(())
    }
    pub fn save(&mut self) -> Result<(), OptionsError> {
        if self.busy() {
            return Err(OptionsError::Busy);
        }
        let options = BuildOptions::new(&self.token, &self.cause);
        self.clear_draft();
        self.submit(Command::Save(options.map_err(|_| OptionsError::Invalid)?))
    }
    pub fn request_forget(&mut self) {
        self.forgetting = self.identity.is_some() && !self.busy();
    }
    pub fn cancel_forget(&mut self) {
        self.forgetting = false;
    }
    pub fn confirm_forget(&mut self) -> Result<bool, OptionsError> {
        if !self.forgetting {
            return Ok(false);
        }
        self.clear_draft();
        self.submit(Command::Forget)?;
        Ok(true)
    }
    pub fn poll(&mut self) {
        if let Some((_, updates)) = &self.worker {
            loop {
                match updates.try_recv() {
                    Ok(update) => {
                        if self.identity.as_ref() != Some(&update.controller) {
                            continue;
                        }
                        let mutation = update.mutation && self.pending == Some(update.id);
                        let inspection = !update.mutation && self.expected == Some(update.id);
                        if !mutation && !inspection {
                            continue;
                        }
                        if mutation {
                            self.pending = None;
                        }
                        self.expected = None;
                        self.loading = false;
                        match update.result {
                            Ok(present) => {
                                self.presence = Some(present);
                                self.error = None;
                            }
                            Err(_) => self.error = Some(OptionsError::Storage),
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        if self.busy() || self.loading {
                            self.error = Some(OptionsError::Worker);
                        }
                        self.pending = None;
                        self.expected = None;
                        self.loading = false;
                        break;
                    }
                }
            }
        }
    }
    pub fn stop(&mut self) {
        self.stopped = true;
        self.close();
        if let Some((worker, _)) = &mut self.worker {
            worker.stop();
        }
    }
    pub fn is_finished(&self) -> bool {
        self.worker
            .as_ref()
            .is_none_or(|(worker, _)| worker.is_finished())
    }
    pub fn join(&mut self) -> Result<(), WorkerError> {
        match &mut self.worker {
            Some((worker, _)) => worker.join(),
            None => Ok(()),
        }
    }
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let mut open = self.open;
        egui::Window::new("Build options")
            .max_height((ctx.content_rect().height() - 48.0).max(200.0)).vscroll(true)
            .default_width(500.0).resizable(false).anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO).open(&mut open).collapsible(false).show(ctx, |ui| {
            if let Some(key) = &self.key { ui.label(format!("{}{}", key.controller, key.relative_url)); }
            ui.label(if self.busy() { "Saving build options…" } else if self.loading { "Checking build options…" } else { match self.presence { Some(true)=>"Build options saved", Some(false)=>"No saved build options", None=>"Build options unavailable" } });
            ui.label("Save replaces both fields. Blank omits a value; saved values are never prefilled.");
            ui.label("Options stay with this saved address until you explicitly Forget them.");
            ui.add_enabled_ui(!self.busy() && !self.stopped, |ui| {
                sensitive_field(ui, "Job build token", &mut self.token, true);
                sensitive_field(ui, "Build cause", &mut self.cause, false);
                if self.forgetting {
                    ui.label("Forget the token and cause for this job?");
                    if ui.button("Confirm forget build options").clicked() && let Err(error) = self.confirm_forget() { self.error = Some(error); }
                    if ui.button("Keep build options").clicked() { self.cancel_forget(); }
                } else {
                    if ui.button("Save build options").clicked() && let Err(error) = self.save() { self.error = Some(error); }
                    if ui.button("Forget build options").clicked() { self.request_forget(); }
                }
            });
            if ui.button("Close build options").clicked() { self.close(); }
            if let Some(error) = self.error { ui.colored_label(egui::Color32::from_rgb(220,60,60), error.to_string()); }
        });
        if !open {
            self.close();
        }
    }
}

#[cfg(test)]
#[path = "../../tests/support/build_options_editor.rs"]
mod tests;
