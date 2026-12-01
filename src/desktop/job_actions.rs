//! One set of monitored job actions for inline controls and the context menu.
use super::{Desktop, navigation::Destinations};
use crate::polling::{JobKey, JobView};
use eframe::egui;

pub(super) enum Command {
    Open(String),
    CopyAddress(String),
    BuildOptions,
    Run,
    OpenParameterForm,
    Abort,
    CancelQueue,
    ClearAcknowledgement,
    AcknowledgeBuild,
    AcknowledgeProject,
    StopMonitoring,
}

pub(super) type Requests = Vec<(JobKey, Command)>;

pub(super) struct Controls<'a> {
    pub desktop: &'a Desktop,
    pub key: &'a JobKey,
    pub destinations: Option<&'a Destinations>,
}

impl Controls<'_> {
    pub fn browser(&self, ui: &mut egui::Ui, requests: &mut Requests) {
        let project = self.destinations.map(|destinations| &destinations.project);
        let console = self
            .destinations
            .and_then(|destinations| destinations.console.as_ref());
        for (label, destination) in [("Open project", project), ("Open console", console)] {
            if ui
                .add_enabled(destination.is_some(), egui::Button::new(label))
                .clicked()
                && let Some(url) = destination
            {
                requests.push((self.key.clone(), Command::Open(url.clone())));
            }
        }
    }

    pub fn build(
        &self,
        ui: &mut egui::Ui,
        requests: &mut Requests,
        builds: &super::builds::BuildActions,
    ) {
        let desktop = self.desktop;
        let active = builds.can_submit() && !desktop.quitting;
        let options = builds.options.available() && !builds.options.busy() && !desktop.quitting;
        let run =
            active && desktop.abort_confirmation.is_none() && desktop.queue_confirmation.is_none();
        let run_control = if desktop.parameterized_job(self.key).is_some() {
            (
                "Build with parameters…",
                desktop.parameter_form(self.key).is_some(),
                Command::OpenParameterForm,
            )
        } else {
            ("Run build", run, Command::Run)
        };
        for (label, enabled, command) in [
            ("Build options", options, Command::BuildOptions),
            run_control,
            (
                "Abort build",
                active && desktop.abort_target(self.key).is_some(),
                Command::Abort,
            ),
            (
                "Cancel queued build",
                active && desktop.queue_target(self.key).is_some(),
                Command::CancelQueue,
            ),
        ] {
            let response = ui.add_enabled(enabled, egui::Button::new(label));
            let response = match command {
                Command::OpenParameterForm => response.on_hover_text("Enter build parameters in Jenkins in your browser."),
                Command::Abort => response.on_hover_text("Requires a current observed running build. You will confirm its exact build number."),
                Command::CancelQueue => response.on_hover_text("Requires a current observed queue item. You will confirm its exact queue ID."),
                _ => response,
            };
            if response.clicked() {
                requests.push((self.key.clone(), command));
            }
        }
    }

    pub fn monitoring(&self, ui: &mut egui::Ui, requests: &mut Requests, inline: bool) {
        let desktop = self.desktop;
        let saved = desktop.configuration.is_project_acknowledged(self.key);
        if saved || desktop.policy.is_acknowledged(self.key) {
            if inline && saved {
                ui.label("Project acknowledgement saved");
            }
            if ui.button("Clear acknowledgement").clicked() {
                requests.push((self.key.clone(), Command::ClearAcknowledgement));
            }
        } else {
            if ui
                .add_enabled(
                    desktop.policy.can_acknowledge_build(self.key),
                    egui::Button::new("Acknowledge build"),
                )
                .clicked()
            {
                requests.push((self.key.clone(), Command::AcknowledgeBuild));
            }
            if ui.button("Acknowledge project").clicked() {
                requests.push((self.key.clone(), Command::AcknowledgeProject));
            }
        }
        if ui.add_enabled(desktop.settings.is_some() && !desktop.quitting, egui::Button::new("Stop monitoring"))
            .on_hover_text("Stops local monitoring only. Jenkins jobs and builds are unchanged. Re-select in Settings to monitor again.")
            .clicked()
        {
            requests.push((self.key.clone(), Command::StopMonitoring));
        }
    }
}

#[derive(Default)]
pub(super) struct Menu {
    owner: Option<JobKey>,
    seen: bool,
}

impl Menu {
    pub fn is_open(&self) -> bool {
        self.owner.is_some()
    }

    pub fn show(
        &mut self,
        title: &egui::Response,
        controls: &Controls<'_>,
        requests: &mut Requests,
    ) {
        let from_keyboard = title.has_focus()
            && title.ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Menu)
                    || input.consume_key(egui::Modifiers::SHIFT, egui::Key::F10)
            });
        if title.secondary_clicked() || from_keyboard {
            self.owner = Some(controls.key.clone());
        }
        if self.owner.as_ref() != Some(controls.key) {
            return;
        }
        self.seen = true;
        let mut open = true;
        egui::Popup::menu(title)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .open_bool(&mut open)
            .show(|ui| {
                let before = requests.len();
                controls.browser(ui, requests);
                if let Some(builds) = &controls.desktop.builds {
                    ui.separator();
                    controls.build(ui, requests, builds);
                }
                ui.separator();
                controls.monitoring(ui, requests, false);
                if requests.len() != before {
                    ui.close();
                }
            });
        if !open {
            if title
                .ctx
                .input(|input| input.key_pressed(egui::Key::Escape))
            {
                title.request_focus();
            }
            self.owner = None;
        }
    }

    pub fn finish_frame(&mut self) {
        if !self.seen {
            self.owner = None;
        }
        self.seen = false;
    }
}

impl Desktop {
    pub(super) fn parameterized_job(&self, key: &JobKey) -> Option<&JobView> {
        self.report.as_ref()?.jobs.get(key).filter(|view| {
            view.snapshot
                .as_ref()
                .is_some_and(|snapshot| snapshot.has_build_parameters)
        })
    }

    fn parameter_form(&self, key: &JobKey) -> Option<String> {
        if self.quitting
            || self.worker_failed
            || self.abort_confirmation.is_some()
            || self.queue_confirmation.is_some()
            || !self
                .builds
                .as_ref()
                .is_some_and(super::builds::BuildActions::can_submit)
            || !self
                .configuration
                .servers()
                .get(&key.controller)
                .is_some_and(|server| server.selected.contains_key(&key.relative_url))
        {
            return None;
        }
        self.report
            .as_ref()
            .filter(|report| !report.cancelled)
            .and_then(|report| report.jobs.get(key))
            .and_then(|view| super::navigation::parameter_form_url(key, view))
    }

    pub(super) fn dispatch_job_commands(&mut self, ctx: &egui::Context, requests: Requests) {
        let mut options_request = None;
        for (key, command) in requests {
            match command {
                Command::Open(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
                Command::CopyAddress(url) => ctx.copy_text(url),
                Command::BuildOptions => options_request = Some(key),
                Command::Run => {
                    let _ = self.request_build(key);
                }
                Command::OpenParameterForm => {
                    if let Some(url) = self.parameter_form(&key) {
                        ctx.open_url(egui::OpenUrl::new_tab(url));
                    }
                }
                Command::Abort => {
                    let _ = self.begin_abort(&key);
                }
                Command::CancelQueue => {
                    let _ = self.begin_cancel_queue(&key);
                }
                Command::ClearAcknowledgement => {
                    if self.settings.is_some() && !self.configuration.is_project_acknowledged(&key)
                    {
                        self.policy.clear_build_acknowledgement(&key);
                        if let Some(alerts) = &mut self.alerts {
                            alerts.invalidate();
                        }
                    } else {
                        let _ = self.acknowledge_project(&key, false);
                    }
                }
                Command::AcknowledgeBuild => {
                    self.policy.acknowledge_build(&key);
                    if let Some(alerts) = &mut self.alerts {
                        alerts.invalidate();
                    }
                }
                Command::AcknowledgeProject => {
                    let _ = self.acknowledge_project(&key, true);
                }
                Command::StopMonitoring => {
                    let _ = self.stop_monitoring(&key, ctx);
                }
            }
        }
        if let Some(builds) = &mut self.builds {
            if let Some(key) = options_request {
                builds.options.bind(key);
            }
            builds.options.show(ctx);
        }
    }
}
