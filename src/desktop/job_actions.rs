//! One set of monitored job actions for inline controls and the context menu.
use super::{Desktop, details, navigation::Destinations};
use crate::polling::{JobKey, JobView};
use eframe::egui::{self, RichText};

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
    pub fn inline(
        &self,
        ui: &mut egui::Ui,
        view: &JobView,
        detail: &details::JobDetails,
        expanded: bool,
        details_open: bool,
        requests: &mut Requests,
    ) {
        if expanded {
            ui.horizontal_wrapped(|ui| self.browser(ui, requests));
        }
        if let Some(builds) = &self.desktop.builds {
            if expanded {
                ui.horizontal_wrapped(|ui| self.build(ui, requests, builds));
            }
            if builds.pending_key() == Some(self.key) {
                ui.label(
                    builds
                        .pending_operation()
                        .unwrap_or(super::builds::BuildOperation::Run)
                        .pending_message(),
                );
            }
            if let Some((target, result)) = &builds.last
                && target == self.key
            {
                let operation = builds
                    .last_operation
                    .unwrap_or(super::builds::BuildOperation::Run);
                match result {
                    Ok(()) => {
                        ui.label(operation.success_message());
                    }
                    Err(error) => {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            operation.error_message(*error),
                        );
                    }
                }
            }
        }
        if !expanded {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for history in &detail.history {
                ui.label(history);
            }
        });
        egui::CollapsingHeader::new("Build details")
            .id_salt("build_details")
            .default_open(details_open)
            .show(ui, |ui| {
                if let Some(destinations) = self.destinations {
                    ui.label("Project address");
                    ui.add(
                        egui::Label::new(&destinations.project)
                            .wrap()
                            .selectable(false),
                    );
                    if ui.button("Copy project address").clicked() {
                        requests.push((
                            self.key.clone(),
                            Command::CopyAddress(destinations.project.clone()),
                        ));
                    }
                }
                for line in &detail.lines {
                    ui.label(line);
                }
                for history in details::history_culprits(view) {
                    ui.add_space(6.0);
                    ui.label(RichText::new(&history.title).strong());
                    for line in &history.lines {
                        ui.add(egui::Label::new(line).wrap());
                    }
                }
            });
        ui.horizontal_wrapped(|ui| self.monitoring(ui, requests, true));
    }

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

    pub fn owner(&self) -> Option<&JobKey> {
        self.owner.as_ref()
    }

    pub fn keep_open_for_frame(&mut self) {
        self.seen = true;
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

    fn open_parameter_form(&self, key: &JobKey, ctx: &egui::Context) {
        if let Some(url) = self.parameter_form(key) {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
    }

    pub(super) fn dispatch_job_commands(&mut self, ctx: &egui::Context, requests: Requests) {
        let has_requests = !requests.is_empty();
        let mut options_request = None;
        for (key, command) in requests {
            match command {
                Command::Open(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
                Command::CopyAddress(url) => ctx.copy_text(url),
                Command::BuildOptions => options_request = Some(key),
                Command::Run => {
                    let _ = self.request_build(key);
                }
                Command::OpenParameterForm => self.open_parameter_form(&key, ctx),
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
                        self.tray_summary = None;
                        if let Some(alerts) = &mut self.alerts {
                            alerts.invalidate();
                        }
                    } else {
                        let _ = self.acknowledge_project(&key, false);
                    }
                }
                Command::AcknowledgeBuild => {
                    self.policy.acknowledge_build(&key);
                    self.tray_summary = None;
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
        if has_requests && self.tray_summary.is_none() {
            ctx.request_repaint();
        }
        if let Some(builds) = &mut self.builds {
            if let Some(key) = options_request {
                builds.options.bind(key);
            }
            builds.options.show(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::Configuration,
        credentials::CredentialVault,
        desktop::{
            Action, DesktopError, Tray, TrayUpdate, WorkerMonitor,
            builds::{BuildActions, JenkinsBuildSource},
        },
        jenkins::{DiscoveredJob, JobEntry, JobSnapshot},
        polling::{JenkinsSource, PollReport},
    };
    use std::{collections::BTreeMap, sync::Arc, time::Duration};

    struct IdleTray;

    impl Tray for IdleTray {
        fn actions(&mut self) -> Vec<Action> {
            Vec::new()
        }

        fn update(&mut self, _: TrayUpdate<'_>) -> Result<(), DesktopError> {
            Ok(())
        }
    }

    #[test]
    fn a_form_command_revalidates_the_captured_job_at_dispatch() {
        let key = JobKey {
            controller: "https://ci.example/context/".into(),
            relative_url: "job/api/".into(),
        };
        let project_url = format!("{}{}", key.controller, key.relative_url);
        let mut config = Configuration::default();
        config.add_server(&key.controller, "Fixture").unwrap();
        let project = DiscoveredJob {
            path: vec!["API".into()],
            job: JobEntry {
                name: "API".into(),
                url: project_url.clone(),
                class: None,
                color: None,
            },
        };
        config
            .set_selected(&key.controller, &[project], true)
            .unwrap();
        let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
        let source = JenkinsSource::new(vault.clone(), Duration::from_secs(1));
        let monitor = WorkerMonitor::spawn(Configuration::default(), Box::new(source));
        let mut desktop = Desktop::new(config, Box::new(monitor), Box::new(IdleTray));
        desktop.builds = Some(BuildActions::new(Arc::new(JenkinsBuildSource::new(vault))));
        let ctx = egui::Context::default();
        desktop.tick(&ctx, 0);
        let snapshot: JobSnapshot = serde_json::from_str(
            r#"{"name":"API","color":"blue","property":[{"_class":"hudson.model.ParametersDefinitionProperty"}]}"#,
        )
        .unwrap();
        desktop.report = Some(PollReport {
            started_at: Duration::ZERO,
            completed_at: Duration::ZERO,
            cancelled: false,
            tray: snapshot.status(),
            jobs: BTreeMap::from([(
                key.clone(),
                JobView {
                    path: vec!["API".into()],
                    snapshot: Some(snapshot),
                    last_success: None,
                    error: None,
                },
            )]),
        });
        let dispatch = |desktop: &mut Desktop| {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                desktop.dispatch_job_commands(
                    ui.ctx(),
                    vec![(key.clone(), Command::OpenParameterForm)],
                );
            });
            output.textures_delta.clear();
            output.platform_output.commands
        };
        assert_eq!(
            dispatch(&mut desktop),
            [egui::OutputCommand::OpenUrl(egui::OpenUrl::new_tab(
                format!("{project_url}build")
            ))]
        );
        desktop
            .configuration
            .remove_server(&key.controller)
            .unwrap();
        assert!(dispatch(&mut desktop).is_empty());
    }
}
