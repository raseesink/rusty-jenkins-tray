//! Desktop session and UI. Blocking monitoring operations remain on its worker.

use crate::{
    BuildResult, BuildStatus, aggregate,
    config::{ConfigStore, Configuration},
    diagnostics::{
        Event, Journal,
        startup::{RuntimeFailure, RuntimeRecorder},
    },
    notifications::{Notification, NotificationState},
    polling::{JobKey, PollReport, WorkerError, WorkerUpdate},
    tray,
};
use eframe::egui::{self, Color32, RichText, ViewportCommand};
use std::{
    collections::{BTreeSet, VecDeque},
    path::Path,
    time::Duration,
};

mod about;
mod alert_controls;
pub mod authentication;
pub mod build_options;
mod build_status;
pub mod builds;
pub mod details;
pub mod instance;
mod job_actions;
mod keyboard;
pub mod login_controls;
mod names;
mod native;
pub mod navigation;
mod order;
mod presentation;
pub mod projects;
mod queue;
pub mod settings;
mod theme;
mod typography;
mod updates;
pub use native::{LaunchOptions, WorkerMonitor, platform_renderer, run};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DesktopError {
    Configuration,
    Worker,
    Tray,
    Window,
    Bundle,
    Arguments,
    AlreadyRunning,
    Instance,
    Activation,
}
impl std::fmt::Display for DesktopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Configuration => "Unable to read configuration.",
            Self::Worker => {
                "Monitoring stopped unexpectedly. Restart the application to reconnect."
            }
            Self::Tray => "The tray icon is unavailable. Keep this window open or quit.",
            Self::Bundle=>"Run from the signed Rusty Jenkins Tray.app bundle.",
            Self::Window => "Unable to start the desktop window.",
            Self::Arguments => "Usage: rusty-jenkins-tray [--background] [--require-bundle] [--preview-tray | [--config PATH] [--smoke [--smoke-output DIR]]]",
            Self::AlreadyRunning => "Rusty Jenkins Tray is already running for these settings. Open it from the existing tray icon.",
            Self::Instance => "Unable to secure exclusive settings ownership. Check the settings folder and try again.",
            Self::Activation => "Unable to reopen the existing session. Check the settings folder and use the tray to open the window.",
        })
    }
}
impl std::error::Error for DesktopError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Open,
    DisplayBuildStatus,
    Settings,
    About,
    Hide,
    Refresh,
    Cancel,
    Quit,
}
pub trait Monitoring {
    fn updates(&mut self) -> Result<Vec<WorkerUpdate>, WorkerError>;
    fn refresh(&mut self, configuration: &Configuration) -> Result<u64, WorkerError>;
    fn cancel(&mut self);
    fn stop(&mut self);
    fn is_finished(&self) -> bool;
    fn join(&mut self) -> Result<(), WorkerError>;
}
pub struct TrayUpdate<'a> {
    pub frame: Option<(BuildStatus, u64)>,
    pub tooltip: Option<&'a str>,
}

pub trait Tray {
    fn actions(&mut self) -> Vec<Action>;
    fn update(&mut self, update: TrayUpdate<'_>) -> Result<(), DesktopError>;
}

pub fn load_configuration(path: Option<&Path>) -> Result<Configuration, DesktopError> {
    match path {
        Some(path) => ConfigStore::open(path)
            .map(|store| store.config().clone())
            .map_err(|_| DesktopError::Configuration),
        None => Ok(Configuration::default()),
    }
}

pub struct Desktop {
    pub configuration: Configuration,
    pub report: Option<PollReport>,
    last_check: Option<time::UtcDateTime>,
    pub activity: VecDeque<Notification>,
    pub error: Option<DesktopError>,
    pub search: String,
    compact_override: Option<bool>,
    compact_save_failed: bool,
    compact_job: Option<JobKey>,
    job_menu: job_actions::Menu,
    collapsed_controllers: BTreeSet<String>,
    job_order: order::JobOrder,
    problems_only: bool,
    pub dark: bool,
    theme_error: bool,
    pub visible: bool,
    pub closed: bool,
    pub settings: Option<settings::ControllerSettings>,
    pub settings_open: bool,
    pub removal_error: Option<settings::SettingsError>,
    pub acknowledgement_error: Option<crate::config::ConfigError>,
    pub builds: Option<builds::BuildActions>,
    pub alerts: Option<crate::alerts::AlertService>,
    pub login: Option<login_controls::Panel>,
    pub updates: crate::release::service::UpdateService,
    pub downloads: crate::release::download::DownloadService,
    pub download_destination: String,
    monitor: Box<dyn Monitoring>,
    tray: Box<dyn Tray>,
    policy: NotificationState,
    expected: u64,
    quitting: bool,
    worker_failed: bool,
    tray_available: bool,
    last_frame: Option<(BuildStatus, u64)>,
    last_tooltip: String,
    last_window_icon: Option<Option<(BuildStatus, u64)>>,
    abort_confirmation: Option<builds::AbortTarget>,
    queue_confirmation: Option<builds::QueueTarget>,
    journal: Journal,
    runtime_journal: RuntimeRecorder,
    about_open: bool,
    about_view: about::View,
    build_status_open: bool,
    copy_requested: bool,
}
impl Desktop {
    pub fn new(
        configuration: Configuration,
        monitor: Box<dyn Monitoring>,
        tray: Box<dyn Tray>,
    ) -> Self {
        Self {
            journal: Journal::default(),
            runtime_journal: RuntimeRecorder::default(),
            about_open: false,
            about_view: about::View::Overview,
            build_status_open: false,
            copy_requested: false,
            abort_confirmation: None,
            queue_confirmation: None,
            dark: configuration.dark_theme(),
            theme_error: false,
            configuration,
            monitor,
            tray,
            report: None,
            last_check: None,
            activity: VecDeque::new(),
            error: None,
            search: String::new(),
            compact_override: None,
            compact_save_failed: false,
            compact_job: None,
            job_menu: job_actions::Menu::default(),
            collapsed_controllers: BTreeSet::new(),
            job_order: order::JobOrder::default(),
            problems_only: false,
            visible: true,
            closed: false,
            settings: None,
            settings_open: false,
            removal_error: None,
            acknowledgement_error: None,
            builds: None,
            alerts: None,
            login: None,
            updates: crate::release::service::UpdateService::default(),
            downloads: crate::release::download::DownloadService::default(),
            download_destination: String::new(),
            policy: NotificationState::default(),
            expected: 0,
            quitting: false,
            worker_failed: false,
            tray_available: true,
            last_frame: None,
            last_tooltip: String::new(),
            last_window_icon: None,
        }
    }
    pub fn status(&self) -> BuildStatus {
        self.effective_status(self.policy.tray())
    }
    fn effective_status(&self, status: BuildStatus) -> BuildStatus {
        if self.worker_failed {
            BuildStatus {
                result: status.result.max(BuildResult::Indeterminate),
                building: false,
                stuck: false,
            }
        } else {
            status
        }
    }
    fn monitoring_failed(&mut self) {
        if !self.worker_failed {
            self.journal.record(Event::WorkerFailed);
            self.runtime_journal.record(RuntimeFailure::Worker);
        }
        self.worker_failed = true;
        self.error = Some(DesktopError::Worker);
    }
    pub fn action(&mut self, action: Action, ctx: &egui::Context) {
        if self.quitting {
            return;
        }
        match action {
            Action::Open => {
                self.visible = true;
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            Action::Settings | Action::About | Action::DisplayBuildStatus => {
                self.navigate_page(action, ctx)
            }
            Action::Hide => {
                if self.tray_available {
                    self.dismiss_transient();
                    self.about_open = false;
                    self.build_status_open = false;
                    self.visible = false;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                }
            }
            Action::Refresh => match self.monitor.refresh(&self.configuration) {
                Ok(id) => {
                    self.expected = id;
                    self.journal.record(Event::RefreshRequested);
                }
                Err(_) => self.monitoring_failed(),
            },
            Action::Cancel => {
                self.journal.record(Event::CancelRequested);
                self.monitor.cancel();
            }
            Action::Quit => {
                self.job_menu = job_actions::Menu::default();
                self.downloads.stop();
                self.updates.stop();
                self.about_open = false;
                self.build_status_open = false;
                self.journal.record(Event::QuitRequested);
                self.abort_confirmation = None;
                self.queue_confirmation = None;
                self.quitting = true;
                if let Some(login) = &mut self.login {
                    login.dismiss();
                    if let Some(service) = &mut login.service {
                        service.stop();
                    }
                }
                self.monitor.stop();
                if let Some(alerts) = &mut self.alerts {
                    alerts.stop();
                }
                if let Some(builds) = &mut self.builds {
                    builds.stop();
                }
                if let Some(settings) = &mut self.settings {
                    settings.import.cancel();
                    settings.stop_discovery();
                    settings.authentication.stop();
                }
            }
        }
    }
    pub fn request_build(&mut self, key: crate::polling::JobKey) -> Result<(), builds::BuildError> {
        if self.quitting {
            return Err(builds::BuildError::Stopped);
        }
        if self.abort_confirmation.is_some() || self.queue_confirmation.is_some() {
            return Err(builds::BuildError::Busy);
        }
        if self.parameterized_job(&key).is_some() {
            return Err(builds::BuildError::ParametersRequired);
        }
        self.builds
            .as_mut()
            .ok_or(builds::BuildError::Stopped)?
            .request(key, &self.configuration)
    }
    fn abort_target(&self, key: &crate::polling::JobKey) -> Option<builds::AbortTarget> {
        if self.worker_failed {
            return None;
        }
        if !self
            .configuration
            .servers()
            .get(&key.controller)
            .is_some_and(|s| s.selected.contains_key(&key.relative_url))
        {
            return None;
        }
        builds::AbortTarget::observed(self.report.as_ref()?, key)
    }
    pub fn begin_abort(&mut self, key: &crate::polling::JobKey) -> Result<(), builds::BuildError> {
        if self.quitting {
            return Err(builds::BuildError::Stopped);
        }
        let builds = self.builds.as_ref().ok_or(builds::BuildError::Stopped)?;
        if !builds.can_submit() {
            return Err(builds::BuildError::Busy);
        }
        self.abort_confirmation = Some(
            self.abort_target(key)
                .ok_or(builds::BuildError::NotRunning)?,
        );
        self.queue_confirmation = None;
        Ok(())
    }
    pub fn confirm_abort(&mut self) -> Result<(), builds::BuildError> {
        if self.quitting {
            return Err(builds::BuildError::Stopped);
        }
        let target = self
            .abort_confirmation
            .take()
            .ok_or(builds::BuildError::NotRunning)?;
        if self.abort_target(target.key()).as_ref() != Some(&target) {
            return Err(builds::BuildError::NotRunning);
        }
        self.builds
            .as_mut()
            .ok_or(builds::BuildError::Stopped)?
            .request_abort(target, &self.configuration)
    }
    fn show_abort_confirmation(&mut self, ctx: &egui::Context) {
        let Some(target) = self.abort_confirmation.clone() else {
            return;
        };
        let eligible = self.abort_target(target.key()).as_ref() == Some(&target);
        let ready = !self.quitting
            && self
                .builds
                .as_ref()
                .is_some_and(builds::BuildActions::can_submit);
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("Confirm build abort").open(&mut open).collapsible(false).resizable(false)
            .default_width(500.0).default_height(160.0).max_height((ctx.content_rect().height()-48.0).max(200.0)).vscroll(true)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO).show(ctx, |ui| {
                ui.heading(format!("Abort build #{}?", target.number()));
                ui.label(format!("{}{}", target.key().controller, target.key().relative_url));
                ui.label("This requests Jenkins to stop this numbered build. It may take time to finish.");
                if !eligible { ui.label(builds::BuildError::NotRunning.to_string()); }
                if !ready { ui.label("Build actions are unavailable or busy."); }
                confirm = ui.add_enabled(eligible && ready, egui::Button::new("Confirm abort")).clicked();
                cancel = ui.button("Cancel abort").clicked();
            });
        if cancel || !open {
            self.abort_confirmation = None;
        } else if confirm {
            let _ = self.confirm_abort();
        }
    }
    pub fn tick(&mut self, ctx: &egui::Context, elapsed_ms: u64) {
        for action in self.tray.actions() {
            self.action(action, ctx);
        }
        if ctx.input(|input| input.viewport().close_requested()) && !self.closed {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.tray_available {
                self.action(Action::Hide, ctx);
            } else {
                self.action(Action::Quit, ctx);
            }
        }
        if let Some(alerts) = &mut self.alerts {
            alerts.poll();
        }
        if !self.quitting
            && self
                .alerts
                .as_mut()
                .is_some_and(|alerts| alerts.take_activation())
        {
            self.action(Action::Open, ctx);
        }
        self.updates
            .set_automatic(self.configuration.automatic_update_checks());
        self.updates.tick(
            Duration::from_millis(elapsed_ms),
            crate::release::service::unix_now(),
        );
        self.downloads.poll();
        if let Some(service) = self.login.as_mut().and_then(|p| p.service.as_mut()) {
            service.poll();
        }
        let build_accepted = self.builds.as_mut().is_some_and(builds::BuildActions::poll);
        if build_accepted && !self.quitting {
            self.action(Action::Refresh, ctx);
        }
        let imported = self
            .settings
            .as_mut()
            .is_some_and(settings::ControllerSettings::poll_import);
        if imported && !self.quitting {
            self.settings_changed(ctx);
        }
        let authentication_changed = if let Some(settings) = &mut self.settings {
            let changed = settings.authentication.poll();
            if changed && !self.quitting {
                settings.reload_projects();
            }
            changed
        } else {
            false
        };
        if authentication_changed && !self.quitting {
            self.action(Action::Refresh, ctx);
        }
        if !self.quitting
            && let Some(settings) = &mut self.settings
        {
            settings.poll_projects();
        }
        if self.quitting {
            if !self.closed
                && self.monitor.is_finished()
                && self.updates.is_finished()
                && self.downloads.is_finished()
                && self
                    .alerts
                    .as_ref()
                    .is_none_or(crate::alerts::AlertService::is_finished)
                && self
                    .builds
                    .as_ref()
                    .is_none_or(builds::BuildActions::is_finished)
                && self
                    .login
                    .as_ref()
                    .and_then(|p| p.service.as_ref())
                    .is_none_or(crate::login::Service::is_finished)
                && self.settings.as_ref().is_none_or(|settings| {
                    settings.discovery_finished()
                        && settings.authentication.is_finished()
                        && settings.import.is_finished()
                })
            {
                if self.monitor.join().is_err() {
                    self.monitoring_failed();
                }
                if let Some(settings) = &mut self.settings
                    && settings.join_discovery().is_err()
                {
                    self.monitoring_failed();
                }
                if let Some(settings) = &mut self.settings
                    && settings.authentication.join().is_err()
                {
                    self.monitoring_failed();
                }
                if let Some(builds) = &mut self.builds {
                    builds.join();
                }
                if let Some(alerts) = &mut self.alerts {
                    let _ = alerts.join();
                }
                if let Some(service) = self.login.as_mut().and_then(|p| p.service.as_mut()) {
                    service.join();
                }
                self.closed = true;
                self.updates.join();
                self.downloads.join();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        } else if !self.worker_failed {
            match self.monitor.updates() {
                Ok(updates) => {
                    for update in updates {
                        if update.request_id == self.expected {
                            let jobs = update.report.jobs.len();
                            let errors = update
                                .report
                                .jobs
                                .values()
                                .filter(|job| job.error.is_some())
                                .count();
                            let cancelled = update.report.cancelled;
                            if !cancelled && jobs != 0 {
                                self.last_check = Some(update.checked_at);
                            }
                            self.journal.record(Event::Report {
                                jobs,
                                errors,
                                cancelled,
                            });
                            self.runtime_journal.record_report(jobs, errors, cancelled);
                            if self.settings.is_some() {
                                self.policy.restore_project_acknowledgements(
                                    self.configuration.project_acknowledgements(),
                                );
                            }
                            let events = self
                                .policy
                                .observe(&update.report, self.configuration.notifications());
                            if let Some(alerts) = &mut self.alerts {
                                alert_controls::submit_events(alerts, &self.configuration, &events);
                            }
                            for event in events {
                                if self.activity.len() == 100 {
                                    self.activity.pop_front();
                                }
                                self.activity.push_back(event);
                            }
                            self.compact_job = self
                                .compact_job
                                .take()
                                .filter(|key| update.report.jobs.contains_key(key));
                            self.report = Some(update.report);
                        }
                    }
                }
                Err(_) => self.monitoring_failed(),
            }
        }
        let mut jobs = tray::JobSummary::default();
        let include_jobs =
            !self.worker_failed && self.report.as_ref().is_some_and(|report| !report.cancelled);
        let status = aggregate(self.policy.tray_jobs().map(|(_, view, status)| {
            if include_jobs {
                jobs.observe(view, status);
            }
            status
        }));
        let status = self.effective_status(status);
        let frame = tray::frame_index(status, elapsed_ms);
        let tooltip = jobs.tooltip(status);
        let update = TrayUpdate {
            frame: (self.last_frame != Some((status, frame))).then_some((status, elapsed_ms)),
            tooltip: (self.last_tooltip != tooltip).then_some(tooltip.as_str()),
        };
        if self.tray_available && (update.frame.is_some() || update.tooltip.is_some()) {
            if self.tray.update(update).is_err() {
                self.journal.record(Event::TrayFailed);
                self.runtime_journal.record(RuntimeFailure::Tray);
                self.tray_available = false;
                self.error = Some(DesktopError::Tray);
                self.visible = true;
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            } else {
                self.last_frame = Some((status, frame));
                self.last_tooltip = tooltip;
            }
        }
        if !self.quitting {
            let window_frame = self
                .configuration
                .status_window_icon()
                .then_some((status, frame));
            if self.last_window_icon != Some(window_frame) {
                let icon = window_frame.map(|_| {
                    std::sync::Arc::new(egui::IconData {
                        rgba: tray::icon_rgba(status, elapsed_ms),
                        width: tray::ICON_SIZE as u32,
                        height: tray::ICON_SIZE as u32,
                    })
                });
                ctx.send_viewport_cmd(ViewportCommand::Icon(icon));
                self.last_window_icon = Some(window_frame);
            }
        }
        ctx.request_repaint_after(Duration::from_millis(tray::FRAME_INTERVAL_MS));
    }
    /// Save before changing policy; failures leave effective state and alerts intact.
    pub fn acknowledge_project(
        &mut self,
        key: &crate::polling::JobKey,
        acknowledged: bool,
    ) -> Result<bool, crate::config::ConfigError> {
        if self.quitting {
            return Ok(false);
        }
        if let Some(settings) = &mut self.settings {
            if let Err(error) = settings.set_project_acknowledged(key, acknowledged) {
                self.acknowledgement_error = Some(error);
                return Err(error);
            }
            self.configuration = settings.configuration().clone();
            self.policy
                .restore_project_acknowledgements(self.configuration.project_acknowledgements());
        } else if !self.policy.set_project_acknowledged(key, acknowledged) {
            return Ok(false);
        }
        if !acknowledged {
            self.policy.clear_build_acknowledgement(key);
        }
        self.acknowledgement_error = None;
        if let Some(alerts) = &mut self.alerts {
            alerts.invalidate();
        }
        Ok(true)
    }
    pub fn stop_monitoring(
        &mut self,
        key: &crate::polling::JobKey,
        ctx: &egui::Context,
    ) -> Result<bool, settings::SettingsError> {
        if self.quitting {
            return Ok(false);
        }
        let Some(settings) = &mut self.settings else {
            return Ok(false);
        };
        match settings.stop_monitoring(key) {
            Ok(true) => {
                self.removal_error = None;
                self.settings_changed(ctx);
                Ok(true)
            }
            Ok(false) => Ok(false),
            Err(error) => {
                self.removal_error = Some(error);
                Err(error)
            }
        }
    }
    pub fn settings_changed(&mut self, ctx: &egui::Context) {
        let Some(settings) = &self.settings else {
            return;
        };
        let mut local_only = self.configuration.clone();
        let saved_compact = settings.configuration().compact_monitor();
        if self.compact_monitor() != saved_compact {
            self.compact_job = None;
            self.job_menu = job_actions::Menu::default();
        }
        self.compact_override = None;
        local_only.set_compact_monitor(saved_compact);
        local_only
            .set_show_project_display_names(settings.configuration().show_project_display_names());
        local_only.set_automatic_update_checks(settings.configuration().automatic_update_checks());
        local_only.set_status_window_icon(settings.configuration().status_window_icon());
        local_only.set_dark_theme(settings.configuration().dark_theme());
        local_only.set_treat_unstable_as_failed(
            settings
                .configuration()
                .notifications()
                .treat_unstable_as_failed,
        );
        if local_only != self.configuration && &local_only == settings.configuration() {
            self.configuration = local_only;
            self.dark = self.configuration.dark_theme();
            self.updates
                .set_automatic(self.configuration.automatic_update_checks());
            return;
        }
        let preferences_only = self.configuration.servers() == settings.configuration().servers()
            && self.configuration.refresh_interval_seconds()
                == settings.configuration().refresh_interval_seconds()
            && (self.configuration.notifications() != settings.configuration().notifications()
                || self.configuration.delivery() != settings.configuration().delivery()
                || self.configuration.custom_sounds() != settings.configuration().custom_sounds());
        if let Some(alerts) = &mut self.alerts {
            alerts.invalidate();
        }
        let previous = std::mem::replace(&mut self.configuration, settings.configuration().clone());
        let trust_unchanged = |address: &str| {
            previous.controller_certificate(address)
                == self.configuration.controller_certificate(address)
        };
        self.collapsed_controllers
            .retain(|controller| self.configuration.servers().contains_key(controller));
        self.dark = self.configuration.dark_theme();
        self.policy
            .restore_project_acknowledgements(self.configuration.project_acknowledgements());
        self.updates
            .set_automatic(self.configuration.automatic_update_checks());
        if self.queue_confirmation.as_ref().is_some_and(|target| {
            !trust_unchanged(&target.key().controller)
                || !self
                    .configuration
                    .servers()
                    .get(&target.key().controller)
                    .is_some_and(|server| server.selected.contains_key(&target.key().relative_url))
        }) {
            self.queue_confirmation = None;
        }
        if self.abort_confirmation.as_ref().is_some_and(|target| {
            !trust_unchanged(&target.key().controller)
                || !self
                    .configuration
                    .servers()
                    .get(&target.key().controller)
                    .is_some_and(|s| s.selected.contains_key(&target.key().relative_url))
        }) {
            self.abort_confirmation = None;
        }
        if let Some(builds) = &mut self.builds
            && builds.options.target().is_some_and(|key| {
                !self
                    .configuration
                    .servers()
                    .get(&key.controller)
                    .is_some_and(|s| s.selected.contains_key(&key.relative_url))
            })
        {
            builds.options.close();
        }
        if let Some(report) = &mut self.report {
            report.jobs.retain(|key, _| {
                trust_unchanged(&key.controller)
                    && self
                        .configuration
                        .servers()
                        .get(&key.controller)
                        .is_some_and(|server| server.selected.contains_key(&key.relative_url))
            });
            self.compact_job = self
                .compact_job
                .take()
                .filter(|key| report.jobs.contains_key(key));
            report.tray = crate::aggregate(report.jobs.values().map(|view| view.status()));
            self.policy
                .observe(report, self.configuration.notifications());
        }
        if !preferences_only {
            self.action(Action::Refresh, ctx);
        }
    }

    fn compact_monitor(&self) -> bool {
        self.compact_override
            .unwrap_or(self.configuration.compact_monitor())
    }

    fn compact_monitor_checkbox(&mut self, ui: &mut egui::Ui) -> bool {
        let mut compact = self.compact_monitor();
        if !ui.checkbox(&mut compact, "Compact view").changed() {
            return false;
        }
        if let Some(settings) = &mut self.settings {
            if settings.set_compact_monitor(compact).is_err() {
                self.compact_save_failed = true;
                return false;
            }
            self.settings_changed(ui.ctx());
        } else {
            self.compact_override = Some(compact);
        }
        self.compact_save_failed = false;
        true
    }

    fn show_monitoring_state(&self, ui: &mut egui::Ui) {
        if let Some(options) = self.builds.as_ref().map(|builds| &builds.options)
            && !options.open
            && let Some(error) = options.error
        {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        if self.acknowledgement_error.is_some() {
            ui.colored_label(
                ui.visuals().error_fg_color,
                "Unable to save acknowledgement. Check the settings file and try again.",
            );
        }
        if let Some(error) = self.removal_error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Unable to stop monitoring. {error}"),
            );
        }
        if let Some(error) = self.alerts.as_ref().and_then(|alerts| alerts.error) {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        if let Some(error) = self.alerts.as_ref().and_then(|alerts| alerts.sound_error) {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Custom build sound: {error}"),
            );
        }
        if let Some(error) = self.login.as_ref().and_then(login_controls::Panel::error) {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        if let Some(error) = self.error {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        if !self.settings_open
            && let Some(error) = self
                .settings
                .as_ref()
                .and_then(|settings| settings.authentication.error)
        {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        if self.quitting {
            ui.label("Stopping monitoring…");
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        presentation::apply(ui, self.dark);
        if self.build_status_open {
            self.show_build_status(ui);
            return;
        }
        let shortcuts = if self.keyboard_allowed(&ctx) && !self.job_menu.is_open() {
            keyboard::collect(&ctx)
        } else {
            keyboard::Intent::default()
        };
        if self.about_open {
            self.show_about(ui);
            return;
        }
        if self.settings_open {
            self.abort_confirmation = None;
            self.queue_confirmation = None;
            if let Some(builds) = &mut self.builds {
                builds.options.close();
            }
            let mut changed = false;
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(ui.style()).inner_margin(24))
                .show(ui, |ui| {
                    let back = ui
                        .horizontal_wrapped(|ui| {
                            let back = ui
                                .add_enabled(
                                    self.settings
                                        .as_ref()
                                        .is_none_or(|s| !s.import.committing()),
                                    egui::Button::new("Back to monitor"),
                                )
                                .clicked();
                            if !back {
                                self.about_button(ui);
                            }
                            back
                        })
                        .inner;
                    if back {
                        self.settings_open = false;
                        if let Some(login) = &mut self.login {
                            login.dismiss();
                        }
                        if let Some(settings) = &mut self.settings {
                            settings.import.cancel();
                            settings.authentication.clear_draft();
                        }
                        return;
                    }
                    if self.about_open {
                        return;
                    }
                    self.show_monitoring_state(ui);
                    if let Some(settings) = &mut self.settings {
                        changed = settings.show_with(ui, self.alerts.as_mut(), self.login.as_mut());
                    }
                });
            if changed {
                self.settings_changed(&ctx);
            }
            return;
        }
        let mut actions = Vec::new();
        let mut project_picker_request = None;
        let mut update_requested = false;
        let mut update_details_requested = false;
        let mut job_requests = job_actions::Requests::new();
        let mut compact_job = self.compact_job.take();
        let mut job_menu = std::mem::take(&mut self.job_menu);
        let allow_job_menu = self.keyboard_allowed(&ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(24))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(typography::heading(ui, "Jenkins", 25.0));
                    ui.label(
                        RichText::new("TRAY MONITOR")
                            .small()
                            .weak(),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(tray::tooltip(self.status()))
                            .color(status_color(self.status().result, self.dark))
                            .strong(),
                    );
                    self.theme_checkbox(ui);
                });
                ui.horizontal_wrapped(|ui| {
                    self.about_button(ui);
                    if ui
                        .add_enabled(self.settings.is_some(), egui::Button::new("Settings"))
                        .clicked()
                    {
                        self.action(Action::Settings, &ctx);
                    }
                    for (label, action) in [
                        ("Refresh", Action::Refresh),
                        ("Cancel refresh", Action::Cancel),
                        ("Hide to tray", Action::Hide),
                        ("Quit", Action::Quit),
                    ] {
                        let response = if action == Action::Refresh {
                            presentation::refresh(ui).on_hover_text(format!("Refresh (F5 or {})", ctx.format_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::R))))
                        } else {
                            ui.button(label)
                        };
                        if response.clicked() {
                            actions.push(action);
                        }
                    }
                    update_requested = self.update_check_button(ui).clicked();
                    update_details_requested = self.update_status_link(ui);
                });
                self.show_monitoring_state(ui);
                if self.theme_error {
                    ui.colored_label(ui.visuals().error_fg_color, "Unable to save theme. Check settings and try again.");
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let label = ui.label("Search jobs");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .id(egui::Id::unique(keyboard::SEARCH_ID))
                            .hint_text("Job or folder")
                            .desired_width(140.0),
                    )
                    .labelled_by(label.id)
                    .on_hover_text(format!("Find jobs ({}). Escape clears focused search.", ctx.format_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::F))));
                    ui.checkbox(&mut self.problems_only, "Problems only")
                        .on_hover_text("Show failed, unstable, indeterminate, stale, or stuck jobs.");
                    if self.compact_monitor_checkbox(ui) {
                        compact_job = None;
                        job_menu = job_actions::Menu::default();
                    }
                    self.job_order.show(ui);
                    if let Some(time) = self.last_check {
                        ui.label(RichText::new(format!("Last check · {}", details::format_utc(time))).small().weak())
                            .on_hover_text("When the last check finished. Individual jobs may still have read errors.");
                    }
                });
                if self.compact_save_failed {
                    ui.colored_label(ui.visuals().error_fg_color, "Unable to save view. Check settings and try again.");
                }
                let query = self.search.to_lowercase();
                let filtered = self.problems_only || !query.is_empty();
                let observations = self.report.as_ref().is_some_and(|report| !report.jobs.is_empty());
                let waiting = !observations && self.configuration.servers().values()
                    .any(|server| !server.selected.is_empty());
                let compact = self.compact_monitor();
                let mut count = 0;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if let Some(report) = &self.report {
                        let current = !report.cancelled && !self.worker_failed;
                        let estimate_at = self.last_check.filter(|_| current);
                        for (controller, settings) in self.configuration.servers() {
                            let mut jobs: Vec<_> = report
                                .jobs
                                .iter()
                                .filter(|(key, view)| {
                                    key.controller == *controller
                                        && names::matches(view, self.configuration.show_project_display_names(), &query)
                                        && (!self.problems_only || {
                                            let status = view.status();
                                            status.result >= BuildResult::Indeterminate
                                                || (current && status.stuck)
                                        })
                                })
                                .collect();
                            if jobs.is_empty() {
                                continue;
                            }
                            count += jobs.len();
                            ui.add_space(10.0);
                            let expanded = ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().button_padding.y = 0.0;
                                let expanded = if !filtered {
                                    controller_disclosure(ui, &mut self.collapsed_controllers, controller, &settings.display_name)
                                } else {
                                    ui.heading(&settings.display_name);
                                    true
                                };
                                let available = !self.quitting && self.settings.as_ref().is_some_and(
                                    |editor| editor.can_open_project_picker(controller),
                                );
                                if project_picker_button(ui, available, "Manage projects", &settings.display_name, controller) {
                                    project_picker_request = Some(controller.clone());
                                }
                                expanded
                            }).inner;
                            ui.add(egui::Label::new(RichText::new(controller).small().weak()).wrap());
                            if !expanded {
                                continue;
                            }
                            self.job_order.sort(&mut jobs);
                            for (key, view) in jobs {
                                ui.push_id((&key.controller, &key.relative_url), |ui| {
                                    egui::Frame::group(ui.style())
                                        .fill(ui.visuals().faint_bg_color)
                                        .inner_margin(if compact { 6 } else { 16 })
                                        .corner_radius(10)
                                        .show(ui, |ui| {
                                            ui.set_min_width((ui.available_width() - 8.0).max(0.0));
                                            let destinations = navigation::Destinations::for_job(key, view);
                                            let raw_path = view.path.join(" / ");
                                            let friendly = if self.configuration.show_project_display_names() { names::friendly_title(view) } else { None };
                                            let title = friendly.as_deref().unwrap_or(&raw_path);
                                            let mut status = view.status();
                                            status.stuck &= current;
                                            let detail = details::JobDetails::from_view(view);
                                            let observations = |ui: &mut egui::Ui| {
                                                presentation::status_badge(ui, status, self.dark)
                                                    .on_hover_text(detail.lines.join("\n"));
                                                if let Some(build) =
                                                    view.snapshot.as_ref().and_then(|snapshot| {
                                                        snapshot.last_build.as_ref()
                                                    })
                                                {
                                                    ui.label(format!(
                                                        "Last build #{}",
                                                        build.number
                                                    ));
                                                    if view.error.is_none()
                                                        && let Some(time) = estimate_at
                                                        && let Some(estimate) = details::running_estimate(build, time)
                                                    {
                                                        ui.label(RichText::new(estimate).small().weak())
                                                            .on_hover_text("Based on the Jenkins estimate and the time of the last check.");
                                                    }
                                                }
                                                if let Some(error) = view.error {
                                                    ui.label(format!("Stale · {error:?}"));
                                                }
                                            };
                                            let mut expanded = true;
                                            let title_response = if compact {
                                                expanded = compact_job.as_ref() == Some(key);
                                                ui.horizontal_wrapped(|ui| {
                                                    let response = ui.add(egui::Button::new(typography::heading(ui, title, 16.0)).selected(expanded))
                                                        .on_hover_text("Click for details. Double-click to open Jenkins. Right-click or Shift+F10 for actions.");
                                                    let double_clicked = response.double_clicked();
                                                    if response.clicked() && !double_clicked {
                                                        expanded = !expanded;
                                                        compact_job = expanded.then(|| key.clone());
                                                    }
                                                    observations(ui);
                                                    if let Some(date) = self.job_order.date_label(view) {
                                                        ui.label(RichText::new(date).small().weak());
                                                    }
                                                    response
                                                }).inner
                                            } else {
                                                ui.add(egui::Label::new(
                                                    typography::heading(ui, title, 20.0),
                                                ).sense(egui::Sense::click()))
                                                    .on_hover_text("Double-click to open Jenkins. Right-click or Shift+F10 for actions.")
                                            };
                                            if title_response.double_clicked()
                                                && let Some(destinations) = &destinations
                                            {
                                                job_requests.push((key.clone(), job_actions::Command::Open(destinations.default.clone())));
                                            }
                                            let controls = job_actions::Controls { desktop: self, key, destinations: destinations.as_ref() };
                                            if allow_job_menu && ui.is_rect_visible(title_response.rect) {
                                                job_menu.show(&title_response, &controls, &mut job_requests);
                                            }
                                            if friendly.is_some() {
                                                ui.label(RichText::new(format!("Project path: {raw_path}")).small().weak());
                                            }
                                            if !compact {
                                                ui.horizontal_wrapped(observations);
                                            }
                                            if current && let Some(queue) = details::queue_status(view) {
                                                ui.add(egui::Label::new(RichText::new(queue).small()).wrap());
                                            }
                                            if expanded {
                                                ui.horizontal_wrapped(|ui| controls.browser(ui, &mut job_requests));
                                            }
                                            if let Some(builds) = &self.builds {
                                                if expanded {
                                                    ui.horizontal_wrapped(|ui| controls.build(ui, &mut job_requests, builds));
                                                }
                                                if builds.pending_key() == Some(key) {
                                                    ui.label(builds.pending_operation().unwrap_or(builds::BuildOperation::Run).pending_message());
                                                }
                                                if let Some((target, result)) = &builds.last
                                                    && target == key
                                                {
                                                    let operation = builds.last_operation.unwrap_or(builds::BuildOperation::Run);
                                                    match result {
                                                        Ok(()) => { ui.label(operation.success_message()); }
                                                        Err(error) => { ui.colored_label(ui.visuals().error_fg_color, operation.error_message(*error)); }
                                                    }
                                                }
                                            }
                                            if !expanded {
                                                return;
                                            }
                                            ui.horizontal_wrapped(|ui| {
                                                for history in &detail.history { ui.label(history); }
                                            });
                                            egui::CollapsingHeader::new("Build details")
                                                .id_salt("build_details")
                                                .show(ui, |ui| {
                                                    if let Some(destinations) = &destinations {
                                                        ui.label("Project address");
                                                        ui.add(egui::Label::new(&destinations.project).wrap().selectable(false));
                                                        if ui.button("Copy project address").clicked() {
                                                            job_requests.push((key.clone(), job_actions::Command::CopyAddress(destinations.project.clone())));
                                                        }
                                                    }
                                                    for line in &detail.lines { ui.label(line); }
                                                    for history in details::history_culprits(view) {
                                                        ui.add_space(6.0);
                                                        ui.label(RichText::new(&history.title).strong());
                                                        for line in &history.lines {
                                                            ui.add(egui::Label::new(line).wrap());
                                                        }
                                                    }
                                                });
                                            ui.horizontal_wrapped(|ui| controls.monitoring(ui, &mut job_requests, true));
                                        });
                                });
                            }
                        }
                        ui.add_space(12.0);
                        ui.label(format!(
                            "Last refresh · {:.1}s since monitoring started",
                            report.completed_at.as_secs_f64()
                        ));
                    }
                    if waiting {
                        ui.label("Connecting to Jenkins…");
                    }
                    for (controller, settings) in self.configuration.servers() {
                        if settings.selected.is_empty() {
                            egui::Frame::group(ui.style())
                                .inner_margin(16)
                                .corner_radius(10)
                                .show(ui, |ui| {
                                    ui.label(typography::heading(ui, &settings.display_name, 20.0));
                                    ui.label(RichText::new(controller).small().weak());
                                    ui.label("Saved server · no projects selected");
                                    let available = !self.quitting && self.settings.as_ref().is_some_and(
                                        |settings| settings.can_open_project_picker(controller),
                                    );
                                    if project_picker_button(ui, available, "Choose projects", &settings.display_name, controller) {
                                        project_picker_request = Some(controller.clone());
                                    }
                                });
                            ui.add_space(10.0);
                        }
                    }
                    if count == 0 && (!waiting || (!self.problems_only && !query.is_empty())) {
                        if self.problems_only && observations {
                            ui.label(if query.is_empty() {
                                "No reported problems."
                            } else {
                                "No problems match your search."
                            });
                        } else if query.is_empty() || self.problems_only {
                            ui.label("No monitored jobs yet.");
                            ui.label("Choose a server and monitored projects in Settings.");
                        } else {
                            ui.label("No jobs match your search.");
                        }
                    }
                    if !self.activity.is_empty() {
                        ui.separator();
                        egui::CollapsingHeader::new("Recent activity")
                            .default_open(true)
                            .show(ui, |ui| {
                                if ui.button("Clear activity").clicked() {
                                    self.activity.clear();
                                }
                                for event in self.activity.iter().rev() {
                                    ui.group(|ui| {
                                        ui.label(RichText::new(event.path.join(" / ")).strong());
                                        ui.colored_label(
                                            status_color(event.result, self.dark),
                                            format!(
                                                "#{} · {}",
                                                event.build_number,
                                                event.kind.label()
                                            ),
                                        );
                                        ui.label(
                                            RichText::new(&event.key.controller).small().weak(),
                                        );
                                    });
                                }
                            });
                    }
                });
            });
        self.compact_job = compact_job;
        job_menu.finish_frame();
        self.job_menu = job_menu;
        let terminal = [Action::Quit, Action::Hide]
            .into_iter()
            .find(|action| actions.contains(action));
        if let Some(action) = terminal {
            self.action(action, &ctx);
        }
        if terminal.is_some()
            || self.about_open
            || self.settings_open
            || !self.visible
            || self.quitting
        {
            self.job_menu = job_actions::Menu::default();
            return;
        }
        if let Some((controller, settings)) = project_picker_request.zip(self.settings.as_mut())
            && settings.open_project_picker(&controller)
        {
            settings.select_servers_and_projects();
            self.navigate_page(Action::Settings, &ctx);
            return;
        }
        if update_requested || update_details_requested {
            self.action(Action::About, &ctx);
            if self.about_open {
                self.about_view = about::View::UpdateDetails { reset_scroll: true };
                if update_requested && !update_details_requested {
                    self.updates.request();
                }
            }
            return;
        }
        self.dispatch_job_commands(&ctx, job_requests);
        if actions.contains(&Action::Cancel) {
            self.action(Action::Cancel, &ctx);
        }
        let refresh_clicked = actions.contains(&Action::Refresh);
        let shortcut_allowed = self.keyboard_allowed(&ctx) && !self.job_menu.is_open();
        if refresh_clicked || (shortcuts.refresh && shortcut_allowed) {
            self.action(Action::Refresh, &ctx);
        }
        if shortcut_allowed {
            let search_id = egui::Id::unique(keyboard::SEARCH_ID);
            if shortcuts.find {
                ctx.memory_mut(|memory| memory.request_focus(search_id));
            } else if shortcuts.clear {
                self.search.clear();
                ctx.memory_mut(|memory| memory.surrender_focus(search_id));
            }
        }
        self.show_abort_confirmation(&ctx);
        self.show_queue_confirmation(&ctx);
    }
}

fn project_picker_button(
    ui: &mut egui::Ui,
    available: bool,
    label: &str,
    name: &str,
    controller: &str,
) -> bool {
    let response = ui
        .push_id(("monitor-project-picker", controller), |ui| {
            ui.add_enabled(available, egui::Button::new(label))
        })
        .inner;
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(format!("{label} for {name}"));
        node.set_description(controller);
    });
    response.clicked()
}

fn controller_disclosure(
    ui: &mut egui::Ui,
    collapsed: &mut BTreeSet<String>,
    controller: &str,
    name: &str,
) -> bool {
    let mut expanded = !collapsed.contains(controller);
    let marker = if expanded { '▾' } else { '▸' };
    let title = typography::heading(ui, &format!("{marker} {name}"), 20.0);
    let response = ui
        .push_id(("monitor-controller", controller), |ui| {
            ui.spacing_mut().button_padding.y = 0.0;
            ui.add(egui::Button::new(title).wrap())
        })
        .inner;
    use egui::accesskit::Action::{Collapse, Expand};
    let change = if expanded { Collapse } else { Expand };
    if response.clicked()
        || ui.input(|input| input.has_accesskit_action_request(response.id, change))
    {
        if expanded {
            collapsed.insert(controller.to_owned());
        } else {
            collapsed.remove(controller);
        }
        expanded = !expanded;
        ui.request_repaint();
    }
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(egui::Role::DisclosureTriangle);
        node.set_label(name);
        node.set_description(controller);
        node.set_expanded(expanded);
        node.add_action(Expand);
        node.add_action(Collapse);
    });
    expanded
}

fn status_color(result: BuildResult, dark: bool) -> Color32 {
    match (result, dark) {
        (BuildResult::Successful, false) => Color32::from_rgb(23, 111, 76),
        (BuildResult::Successful, true) => Color32::from_rgb(109, 215, 165),
        (BuildResult::Unstable, false) => Color32::from_rgb(133, 86, 10),
        (BuildResult::Unstable, true) => Color32::from_rgb(242, 197, 107),
        (BuildResult::Failed, false) => Color32::from_rgb(171, 45, 60),
        (BuildResult::Failed, true) => Color32::from_rgb(255, 145, 155),
        (_, false) => Color32::from_rgb(88, 102, 102),
        (_, true) => Color32::from_rgb(163, 182, 181),
    }
}
