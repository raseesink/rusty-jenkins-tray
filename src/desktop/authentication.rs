//! Secure-store operations remain on their worker; widgets never prefill secrets.
mod worker;
use crate::{
    credentials::{CredentialError, Credentials},
    polling::WorkerError,
};
use eframe::egui;
use std::sync::mpsc::{Receiver, TryRecvError};
pub use worker::{
    Command, CommandWorker, CredentialBackend, CredentialCommand, CredentialUpdate,
    CredentialWorker,
};
use zeroize::{Zeroize, Zeroizing};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthenticationError {
    NoController,
    Busy,
    Credentials(CredentialError),
    Worker(WorkerError),
}
impl std::fmt::Display for AuthenticationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoController => "Save or select a server before changing authentication.",
            Self::Busy => "Wait for the credential change to finish.",
            Self::Credentials(CredentialError::InvalidCredentials) => {
                "Enter a valid username and API token."
            }
            Self::Credentials(_) => "Unable to access the secure credential store. Try again.",
            Self::Worker(_) => {
                "Credential management stopped unexpectedly. Restart the application."
            }
        })
    }
}
impl std::error::Error for AuthenticationError {}
#[derive(Default)]
pub struct Authentication {
    pub username: Zeroizing<String>,
    pub token: Zeroizing<String>,
    pub presence: Option<bool>,
    pub loading: bool,
    pub error: Option<AuthenticationError>,
    controller: Option<String>,
    worker: Option<(CredentialWorker, Receiver<CredentialUpdate>)>,
    expected: Option<(u64, String)>,
    pending: Option<(u64, String)>,
    forgetting: bool,
}
impl Authentication {
    pub fn attach(&mut self, worker: (CredentialWorker, Receiver<CredentialUpdate>)) {
        self.worker = Some(worker);
        let controller = self.controller.clone();
        self.bind(controller.as_deref());
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn clear_draft(&mut self) {
        self.username.zeroize();
        self.token.zeroize();
        self.forgetting = false;
    }
    pub fn bind(&mut self, controller: Option<&str>) -> bool {
        if self.busy() {
            return false;
        }
        self.clear_draft();
        self.controller = controller.map(String::from);
        self.expected = None;
        self.presence = None;
        self.loading = false;
        self.error = None;
        if let Some((worker, _)) = &mut self.worker {
            worker.invalidate_reads();
            if let Some(controller) = &self.controller {
                match worker.request(controller, CredentialCommand::Inspect) {
                    Ok(id) => {
                        self.expected = Some((id, controller.clone()));
                        self.loading = true;
                    }
                    Err(error) => self.error = Some(AuthenticationError::Worker(error)),
                }
            }
        }
        true
    }
    fn submit(&mut self, command: CredentialCommand) -> Result<(), AuthenticationError> {
        if self.busy() {
            return Err(AuthenticationError::Busy);
        }
        let controller = self
            .controller
            .as_ref()
            .ok_or(AuthenticationError::NoController)?;
        let (worker, _) = self
            .worker
            .as_mut()
            .ok_or(AuthenticationError::Worker(WorkerError::Closed))?;
        let id = worker
            .request(controller, command)
            .map_err(AuthenticationError::Worker)?;
        self.pending = Some((id, controller.clone()));
        self.expected = None;
        self.loading = false;
        self.error = None;
        Ok(())
    }
    pub fn save(&mut self) -> Result<(), AuthenticationError> {
        if self.busy() {
            return Err(AuthenticationError::Busy);
        }
        if self.controller.is_none() {
            self.clear_draft();
            return Err(AuthenticationError::NoController);
        }
        let credentials = Credentials::new(&self.username, &self.token);
        self.clear_draft();
        self.submit(CredentialCommand::Save(
            credentials.map_err(AuthenticationError::Credentials)?,
        ))
    }
    pub fn request_forget(&mut self) {
        self.forgetting = self.controller.is_some() && !self.busy();
    }
    pub fn cancel_forget(&mut self) {
        self.forgetting = false;
    }
    pub fn confirm_forget(&mut self) -> Result<bool, AuthenticationError> {
        if !self.forgetting {
            return Ok(false);
        }
        self.clear_draft();
        self.submit(CredentialCommand::Forget)?;
        Ok(true)
    }
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some((_, updates)) = &self.worker {
            loop {
                match updates.try_recv() {
                    Ok(update) => {
                        let identity = (update.id, update.controller.clone());
                        let mutation = update.mutation && self.pending.as_ref() == Some(&identity);
                        let inspection = !update.mutation
                            && self.expected.as_ref() == Some(&identity)
                            && self.controller.as_ref() == Some(&update.controller);
                        if mutation || inspection {
                            if mutation {
                                self.pending = None;
                                changed |= update.result.is_ok();
                            }
                            self.expected = None;
                            self.loading = false;
                            match update.result {
                                Ok(present) => {
                                    self.presence = Some(present);
                                    self.error = None;
                                }
                                Err(error) => {
                                    self.error = Some(AuthenticationError::Credentials(error))
                                }
                            }
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        if self.busy() || self.loading {
                            self.error = Some(AuthenticationError::Worker(WorkerError::Closed));
                        }
                        self.pending = None;
                        self.expected = None;
                        self.loading = false;
                        break;
                    }
                }
            }
        }
        changed
    }
    pub fn stop(&mut self) {
        self.clear_draft();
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
    pub fn show(&mut self, ui: &mut egui::Ui) {
        if self.worker.is_none() {
            return;
        }
        ui.separator();
        ui.heading("Authentication");
        if self.controller.is_none() {
            ui.label("Save or select a server to configure authentication.");
            return;
        }
        ui.label("Applies to the saved server address.");
        ui.label(if self.busy() {
            "Saving authentication…"
        } else if self.loading {
            "Checking authentication…"
        } else {
            match self.presence {
                Some(true) => "Credentials saved",
                Some(false) => "Anonymous access",
                None => "Authentication unavailable",
            }
        });
        ui.add_enabled_ui(!self.busy(), |ui| {
            sensitive_field(ui, "Username", &mut self.username, false);
            sensitive_field(ui, "API token", &mut self.token, true);
            if self.forgetting {
                ui.label("Forget credentials for this server?");
                if ui.button("Confirm forget").clicked()
                    && let Err(error) = self.confirm_forget()
                {
                    self.error = Some(error);
                }
                if ui.button("Keep credentials").clicked() {
                    self.cancel_forget();
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Save credentials").clicked()
                        && let Err(error) = self.save()
                    {
                        self.error = Some(error);
                    }
                    if ui.button("Forget credentials").clicked() {
                        self.request_forget();
                    }
                    if ui.button("Discard credential draft").clicked() {
                        self.clear_draft();
                    }
                });
            }
        });
        if let Some(error) = self.error {
            ui.colored_label(egui::Color32::from_rgb(220, 60, 60), error.to_string());
        }
    }
}
pub(super) fn sensitive_field(
    ui: &mut egui::Ui,
    label: &str,
    text: &mut String,
    password: bool,
) -> egui::Id {
    let label = ui.label(label);
    let mut output = egui::TextEdit::singleline(text).password(password).show(ui);
    output.response.response.clone().labelled_by(label.id);
    output.state.clear_undoer();
    let id = output.response.id;
    output.state.store(ui.ctx(), id);
    id
}

#[cfg(test)]
#[path = "../../tests/support/authentication.rs"]
mod tests;
