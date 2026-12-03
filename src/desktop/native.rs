use super::projects::{DiscoveryWorker, JenkinsDiscovery};
use super::settings::{ControllerSettings, SettingsError, configuration_path};
use super::{Action, Desktop, DesktopError, Monitoring, Tray, TrayUpdate};
use crate::{
    BuildStatus,
    config::Configuration,
    credentials::{CredentialError, CredentialVault},
    jenkins::{DiscoveredJob, JobEntry, JobSnapshot},
    polling::{JenkinsSource, PollError, SnapshotSource, Worker, WorkerError, WorkerUpdate},
    tray,
};
use eframe::egui;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU32, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    time::{Duration, Instant},
};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

/// Shipping renderer policy, also used by the isolated native initialization probe.
pub fn platform_renderer() -> eframe::Renderer {
    #[cfg(target_os = "windows")]
    {
        eframe::Renderer::Wgpu
    }
    #[cfg(not(target_os = "windows"))]
    {
        eframe::Renderer::Glow
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LaunchOptions {
    pub configuration: Option<PathBuf>,
    pub smoke: bool,
    pub preview_tray: bool,
    pub background: bool,
    pub require_bundle: bool,
    pub smoke_output: PathBuf,
}
impl Default for LaunchOptions {
    fn default() -> Self {
        Self {
            configuration: None,
            smoke: false,
            preview_tray: false,
            background: false,
            require_bundle: false,
            smoke_output: PathBuf::from("target"),
        }
    }
}
impl LaunchOptions {
    pub fn parse(arguments: Vec<OsString>) -> Result<Self, DesktopError> {
        let mut options = Self::default();
        let mut output_supplied = false;
        let mut args = arguments.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--smoke") => options.smoke = true,
                Some("--preview-tray") => options.preview_tray = true,
                Some("--background") => options.background = true,
                Some("--require-bundle") => options.require_bundle = true,
                Some("--smoke-output") => {
                    options.smoke_output = args.next().ok_or(DesktopError::Arguments)?.into();
                    output_supplied = true;
                }
                Some("--config") => {
                    options.configuration = Some(args.next().ok_or(DesktopError::Arguments)?.into())
                }
                _ => return Err(DesktopError::Arguments),
            }
        }
        if output_supplied && !options.smoke {
            return Err(DesktopError::Arguments);
        }
        if options.preview_tray && (options.smoke || options.configuration.is_some()) {
            return Err(DesktopError::Arguments);
        }
        Ok(options)
    }

    fn uses_fixture(&self) -> bool {
        self.smoke || self.preview_tray
    }
}

pub struct WorkerMonitor {
    worker: Worker,
    updates: Receiver<WorkerUpdate>,
    wake_context: Arc<OnceLock<egui::Context>>,
}
impl WorkerMonitor {
    pub fn spawn(configuration: Configuration, source: Box<dyn SnapshotSource>) -> Self {
        let wake_context = Arc::new(OnceLock::<egui::Context>::new());
        let target = wake_context.clone();
        let (worker, updates) = Worker::spawn_with_wake(configuration, source, move || {
            if let Some(ctx) = target.get() {
                ctx.request_repaint();
            }
        });
        Self {
            worker,
            updates,
            wake_context,
        }
    }
}
impl Monitoring for WorkerMonitor {
    fn updates(&mut self) -> Result<Vec<WorkerUpdate>, WorkerError> {
        let mut updates = Vec::new();
        loop {
            match self.updates.try_recv() {
                Ok(update) => updates.push(update),
                Err(TryRecvError::Empty) => return Ok(updates),
                Err(TryRecvError::Disconnected) => {
                    return if updates.is_empty() {
                        Err(WorkerError::Closed)
                    } else {
                        Ok(updates)
                    };
                }
            }
        }
    }
    fn refresh(&mut self, configuration: &Configuration) -> Result<u64, WorkerError> {
        self.worker.refresh(configuration.clone())
    }
    fn cancel(&mut self) {
        self.worker.cancel();
    }
    fn stop(&mut self) {
        self.worker.request_stop();
    }
    fn is_finished(&self) -> bool {
        self.worker.is_finished()
    }
    fn join(&mut self) -> Result<(), WorkerError> {
        self.worker.shutdown()
    }
}

struct NativeTray {
    icon: TrayIcon,
    actions: Receiver<Action>,
}
fn tray_menu(settings_available: bool, preview: bool) -> [(&'static str, &'static str, bool); 7] {
    let (open, quit) = if preview {
        ("Open Tray Preview", "Quit Tray Preview")
    } else {
        ("Open Jenkins", "Quit")
    };
    [
        ("open", open, true),
        ("build-status", "Display build status", true),
        ("settings", "Settings", settings_available),
        ("about", "About", true),
        ("hide", "Hide window", true),
        ("refresh", "Refresh", true),
        ("quit", quit, true),
    ]
}
impl NativeTray {
    fn create(
        settings_available: bool,
        preview: bool,
        ctx: &egui::Context,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let menu = Menu::new();
        for (id, label, enabled) in tray_menu(settings_available, preview) {
            // Fresh, unique items on a new menu cannot violate menu ownership.
            menu.append(&MenuItem::with_id(id, label, enabled, None))
                .expect("new menu owns each unique item once");
        }
        let (actions, menu_events, tray_events) = native_action_channel(ctx);
        MenuEvent::set_event_handler(Some(menu_events));
        TrayIconEvent::set_event_handler(Some(tray_events));
        TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Jenkins: Unknown")
            .build()
            .map(|icon| Self { icon, actions })
            .map_err(Into::into)
    }
}
fn native_action_channel(
    ctx: &egui::Context,
) -> (
    Receiver<Action>,
    impl Fn(MenuEvent) + Send + Sync + 'static,
    impl Fn(TrayIconEvent) + Send + Sync + 'static,
) {
    let (submit, actions) = mpsc::channel();
    let ctx = ctx.clone();
    let enqueue = move |action| {
        if let Some(action) = action
            && submit.send(action).is_ok()
        {
            ctx.request_repaint();
        }
    };
    let enqueue_menu = enqueue.clone();
    (
        actions,
        move |event| enqueue_menu(menu_action(event)),
        move |event| enqueue(click_action(event)),
    )
}

fn menu_action(event: MenuEvent) -> Option<Action> {
    match event.id.as_ref() {
        "open" => Some(Action::Open),
        "build-status" => Some(Action::DisplayBuildStatus),
        "settings" => Some(Action::Settings),
        "about" => Some(Action::About),
        "hide" => Some(Action::Hide),
        "refresh" => Some(Action::Refresh),
        "quit" => Some(Action::Quit),
        _ => None,
    }
}
fn click_action(event: TrayIconEvent) -> Option<Action> {
    matches!(
        event,
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        }
    )
    .then_some(Action::Open)
}
impl Tray for NativeTray {
    fn actions(&mut self) -> Vec<Action> {
        self.actions.try_iter().collect()
    }
    fn update(&mut self, update: TrayUpdate<'_>) -> Result<(), DesktopError> {
        install_tray_update(
            update,
            &mut |status, elapsed_ms| {
                let icon = Icon::from_rgba(
                    tray::icon_rgba(status, elapsed_ms),
                    tray::ICON_SIZE as u32,
                    tray::ICON_SIZE as u32,
                )
                .expect("renderer produces exactly 32x32 RGBA");
                self.icon.set_icon(Some(icon))
            },
            &mut |text| self.icon.set_tooltip(Some(text)),
        )
    }
}
fn native_result(result: tray_icon::Result<()>) -> Result<(), DesktopError> {
    result.map_err(|_| DesktopError::Tray)
}
fn install_tray_update(
    update: TrayUpdate<'_>,
    icon: &mut dyn FnMut(BuildStatus, u64) -> tray_icon::Result<()>,
    tooltip: &mut dyn FnMut(&str) -> tray_icon::Result<()>,
) -> Result<(), DesktopError> {
    let icon_result = update
        .frame
        .map_or(Ok(()), |(status, elapsed_ms)| icon(status, elapsed_ms));
    native_result(icon_result)?;
    native_result(update.tooltip.map_or(Ok(()), tooltip))
}

struct NativeApp {
    desktop: Desktop,
    activation: Option<Arc<super::instance::InstanceGuard>>,
    epoch: Instant,
    smoke: bool,
    background: bool,
    smoke_output: PathBuf,
    phase: u64,
    smoke_flags: Arc<AtomicU32>,
}
impl eframe::App for NativeApp {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let ms = self.epoch.elapsed().as_millis().min(u64::MAX as u128) as u64;
        if self.smoke && self.background && self.phase == 0 && !self.desktop.visible {
            self.smoke_flags.fetch_or(64, Ordering::Relaxed);
        }
        let phase = if self.smoke {
            smoke_phase(self.phase, self.smoke_flags.load(Ordering::Relaxed), ms)
        } else {
            self.phase
        };
        if self.smoke && phase > self.phase {
            self.phase = phase;
            if self.background && phase == 1 {
                self.desktop.action(Action::Open, ctx);
            }
            self.desktop.action(
                smoke_action(phase).expect("smoke transitions enter lifecycle stages 1 through 4"),
                ctx,
            );
            if phase == 1 {
                capture(
                    ctx,
                    self.smoke_output.join("desktop-smoke-light.png"),
                    16,
                    self.smoke_flags.clone(),
                );
            }
            if phase == 2 {
                self.desktop.dark = true;
                ctx.set_theme(egui::Theme::Dark);
            }
            if phase == 3 {
                capture(
                    ctx,
                    self.smoke_output.join("desktop-smoke-dark.png"),
                    32,
                    self.smoke_flags.clone(),
                );
            }
        }
        let animation_ms = match (self.smoke, phase) {
            (true, 2) => smoke_elapsed(self.smoke_flags.load(Ordering::Relaxed)),
            // Start on a different frame so hiding forces an actual first update.
            (true, _) => (tray::FRAME_COUNT - 1) * tray::FRAME_INTERVAL_MS,
            (false, _) => ms,
        };
        let previous_frame = self.desktop.last_frame;
        self.desktop.tick(ctx, animation_ms);
        // Drain terminal tray actions before considering an external reveal request.
        if !self.desktop.quitting
            && let Some(owner) = &self.activation
        {
            match owner.take_open_request() {
                Ok(true) => self.desktop.action(Action::Open, ctx),
                Ok(false) => {}
                Err(_) => {
                    self.activation = None;
                    self.desktop.action(Action::Open, ctx);
                    self.desktop.error = Some(DesktopError::Activation);
                }
            }
        }
        if self.smoke {
            ctx.request_repaint_after(Duration::from_millis(tray::FRAME_INTERVAL_MS));
            let mut flags = 0;
            if self.desktop.report.is_some() {
                flags |= 1;
            }
            if phase == 2 && !self.desktop.visible {
                flags |= 2;
            }
            if phase == 3 && self.desktop.visible {
                flags |= 4;
            }
            if self.desktop.closed && self.desktop.error.is_none() {
                flags |= 8;
            }
            if phase == 2
                && self.desktop.last_frame != previous_frame
                && let Some((status, frame)) = self.desktop.last_frame
                && status.building
            {
                flags |= 1 << (8 + frame);
            }
            self.smoke_flags.fetch_or(flags, Ordering::Relaxed);
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        if !self.desktop.visible {
            // Glow orders the root window onscreen after the first paint.
            // Viewport commands apply after that step.
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Visible(false));
            return;
        }
        self.desktop.show(ui);
    }
}
const SMOKE_FRAME_BITS: u32 = (1 << tray::FRAME_COUNT) - 1;
const SMOKE_FRAMES: u32 = SMOKE_FRAME_BITS << 8;

// Smoke transitions are causal; slow rendering must not skip required fixture work.
fn smoke_phase(phase: u64, flags: u32, elapsed_ms: u64) -> u64 {
    if elapsed_ms >= 20_000 && phase < 4 {
        return 4;
    }
    let ready = match phase {
        0 => flags & 1 == 1,
        1 => flags & 0x11 == 0x11,
        2 => flags & (SMOKE_FRAMES | 2) == SMOKE_FRAMES | 2,
        3 => flags & 36 == 36,
        _ => false,
    };
    if ready { phase + 1 } else { phase }
}
fn smoke_elapsed(flags: u32) -> u64 {
    let missing = !(flags >> 8) & SMOKE_FRAME_BITS;
    let frame = if missing == 0 {
        tray::FRAME_COUNT - 1
    } else {
        missing.trailing_zeros() as u64
    };
    frame * tray::FRAME_INTERVAL_MS
}
fn smoke_action(phase: u64) -> Option<Action> {
    match phase {
        1 => Some(Action::Refresh),
        2 => Some(Action::Hide),
        3 => Some(Action::Open),
        4 => Some(Action::Quit),
        _ => None,
    }
}

struct Fixture;
impl SnapshotSource for Fixture {
    fn begin_refresh(&mut self) {}
    fn snapshot(&mut self, _: &str, url: &str) -> Result<JobSnapshot, PollError> {
        let building = url.ends_with("job/api/");
        let timestamp = time::UtcDateTime::now().unix_timestamp().max(0) * 1000;
        Ok(serde_json::from_value(serde_json::json!({
            "name": "Fixture",
            "color": if building { "red_anime" } else { "blue" },
            "lastBuild": {
                "number": 42,
                "building": building,
                "result": (!building).then_some("SUCCESS"),
                "timestamp": timestamp,
                "estimatedDuration": 180_000
            }
        }))
        .expect("static fixture schema"))
    }
}
fn fixture_configuration() -> Configuration {
    let mut config = Configuration::default();
    config.set_status_window_icon(true);
    config
        .add_server("https://saved.smoke.invalid/", "Staging CI")
        .expect("static unmonitored controller URL");
    let base = config
        .add_server("https://smoke.invalid/jenkins/", "Production CI")
        .expect("static controller URL");
    for (name, path) in [
        ("api", vec!["Platform", "API"]),
        ("web", vec!["Platform", "Web"]),
    ] {
        config
            .set_selected(
                &base,
                &[DiscoveredJob {
                    path: path.into_iter().map(String::from).collect(),
                    job: JobEntry {
                        name: name.into(),
                        url: format!("{base}job/{name}/"),
                        class: None,
                        color: None,
                    },
                }],
                true,
            )
            .expect("static job URL");
    }
    config
}
fn window_result(result: eframe::Result) -> Result<(), DesktopError> {
    result.map_err(|_| DesktopError::Window)
}

fn save_screenshot(image: &egui::ColorImage, path: &Path) -> Result<(), DesktopError> {
    screenshot_result(image::save_buffer(
        path,
        image.as_raw(),
        image.width() as u32,
        image.height() as u32,
        image::ColorType::Rgba8,
    ))
}
fn screenshot_result(result: image::ImageResult<()>) -> Result<(), DesktopError> {
    result.map_err(|_| DesktopError::Window)
}
fn capture(ctx: &egui::Context, path: PathBuf, flag: u32, flags: Arc<AtomicU32>) {
    ctx.request_screenshot(move |image| {
        if save_screenshot(&image, &path).is_ok() {
            flags.fetch_or(flag, Ordering::Relaxed);
        }
    });
}
fn smoke_result(enabled: bool, background: bool, flags: u32) -> Result<(), DesktopError> {
    let required = SMOKE_FRAMES | if background { 0x7f } else { 0x3f };
    if enabled && flags & required != required {
        eprintln!(
            "Native smoke evidence incomplete: observed={flags:04x} required={required:04x} missing={:04x}",
            required & !flags
        );
        Err(DesktopError::Window)
    } else {
        Ok(())
    }
}
type Prepared = (
    Configuration,
    WorkerMonitor,
    Option<ControllerSettings>,
    Option<super::builds::BuildActions>,
    Option<crate::alerts::AlertService>,
);

struct NativeServices {
    builds: super::builds::BuildActions,
    monitor: WorkerMonitor,
    discovery: (DiscoveryWorker, Receiver<super::projects::DiscoveryUpdate>),
    import_vault: CredentialVault,
    authentication: (
        super::authentication::CredentialWorker,
        Receiver<super::authentication::CredentialUpdate>,
    ),
}
fn monitor_from_vault(
    configuration: Configuration,
    vault: Result<CredentialVault, CredentialError>,
) -> Result<NativeServices, DesktopError> {
    let vault = vault.map_err(|_| DesktopError::Worker)?;
    let (discovery, updates) =
        DiscoveryWorker::spawn(Box::new(JenkinsDiscovery::new(vault.clone())));
    let authentication = super::authentication::CredentialWorker::spawn(Box::new(vault.clone()));
    let mut builds = super::builds::BuildActions::new(Arc::new(
        super::builds::JenkinsBuildSource::new(vault.clone()),
    ));
    builds
        .options
        .attach(super::authentication::CommandWorker::spawn(Box::new(
            vault.clone(),
        )));
    Ok(NativeServices {
        builds,
        monitor: WorkerMonitor::spawn(
            configuration,
            Box::new(JenkinsSource::new(vault.clone(), Duration::from_secs(10))),
        ),
        discovery: (discovery, updates),
        import_vault: vault.clone(),
        authentication,
    })
}
fn configuration_error(_: SettingsError) -> DesktopError {
    DesktopError::Configuration
}
fn prepare(options: &LaunchOptions) -> Result<Prepared, DesktopError> {
    prepare_with_directory(options, dirs::config_dir())
}
fn prepare_with_directory(
    options: &LaunchOptions,
    directory: Option<PathBuf>,
) -> Result<Prepared, DesktopError> {
    prepare_with_identity(options, directory, crate::bundle::application_identifier())
}
fn prepare_with_identity(
    options: &LaunchOptions,
    directory: Option<PathBuf>,
    identifier: Option<String>,
) -> Result<Prepared, DesktopError> {
    if options.require_bundle {
        verify_bundle(identifier.as_deref())?;
    }
    if options.smoke {
        std::fs::create_dir_all(&options.smoke_output).map_err(|_| DesktopError::Window)?;
    }
    if options.uses_fixture() {
        let configuration = fixture_configuration();
        let monitor = WorkerMonitor::spawn(configuration.clone(), Box::new(Fixture));
        Ok((configuration, monitor, None, None, None))
    } else {
        let path = configuration_path(options.configuration.as_deref(), directory.as_deref())
            .map_err(configuration_error)?;
        let mut settings = ControllerSettings::open(&path).map_err(configuration_error)?;
        let configuration = settings.configuration().clone();
        monitor_from_vault(configuration.clone(), CredentialVault::native()).map(|services| {
            settings.import.attach(services.import_vault);
            settings.attach_discovery(services.discovery);
            settings.authentication.attach(services.authentication);
            (
                configuration,
                services.monitor,
                Some(settings),
                Some(services.builds),
                Some(crate::alerts::AlertService::spawn(Box::new(
                    crate::alerts::native::NativeAlerts::default(),
                ))),
            )
        })
    }
}

pub fn run(options: LaunchOptions) -> Result<(), DesktopError> {
    let title = if options.preview_tray {
        "Rusty Jenkins Tray Preview"
    } else {
        "Rusty Jenkins Tray"
    };
    run_with(options, &mut |options, creator| {
        eframe::run_native(title, options, creator)
    })
}
fn run_with(
    options: LaunchOptions,
    launch: &mut dyn FnMut(eframe::NativeOptions, eframe::AppCreator<'static>) -> eframe::Result,
) -> Result<(), DesktopError> {
    run_with_directory(options, dirs::config_dir(), launch)
}
fn run_with_directory(
    mut options: LaunchOptions,
    directory: Option<PathBuf>,
    launch: &mut dyn FnMut(eframe::NativeOptions, eframe::AppCreator<'static>) -> eframe::Result,
) -> Result<(), DesktopError> {
    if options.require_bundle {
        verify_bundle(crate::bundle::application_identifier().as_deref())?;
    }
    let instance = if options.uses_fixture() {
        None
    } else {
        let path = configuration_path(options.configuration.as_deref(), directory.as_deref())
            .map_err(configuration_error)?;
        match super::instance::InstanceGuard::acquire(&path).map_err(|_| DesktopError::Instance)? {
            Some(guard) => {
                options.configuration = Some(guard.configuration_path().to_owned());
                Some(Arc::new(guard))
            }
            None => {
                return if options.background {
                    Ok(())
                } else {
                    super::instance::InstanceGuard::request_open(&path)
                        .map_err(|_| DesktopError::Activation)
                };
            }
        }
    };
    use crate::diagnostics::startup::{Lifecycle, StartupJournal, nonfatal, with_runtime_journal};
    let mut journal = instance
        .as_ref()
        .and_then(|guard| nonfatal(StartupJournal::start(guard.configuration_path())));
    let result = (|| {
        let (configuration, monitor, settings, builds, alerts) = prepare(&options)?;
        if let Some(journal) = &mut journal {
            nonfatal(journal.record(Lifecycle::Ready));
        }
        let login = if options.uses_fixture() {
            None
        } else {
            Some(super::login_controls::Panel::new(
                crate::login::native::service(
                    options.configuration.as_deref(),
                    directory.as_deref(),
                ),
            ))
        };
        let flags = Arc::new(AtomicU32::new(0));
        // Configuration parsing is local; transport initialization stays on its worker.
        let updates = if options.uses_fixture() {
            crate::release::service::UpdateService::default()
        } else {
            crate::release::service::UpdateService::packaged()
        };
        let app_flags = flags.clone();
        let activation = instance.clone();
        let native_options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([960.0, 680.0])
                .with_visible(!options.background)
                .with_min_inner_size([640.0, 420.0]),
            renderer: platform_renderer(),
            ..Default::default()
        };
        let result = with_runtime_journal(journal.as_mut(), |runtime_journal| {
            launch(
                native_options,
                Box::new(move |creation| {
                    let ctx = &creation.egui_ctx;
                    let _ = monitor.wake_context.set(ctx.clone());
                    NativeTray::create(settings.is_some(), options.preview_tray, ctx).map(|tray| {
                        let mut desktop =
                            Desktop::new(configuration, Box::new(monitor), Box::new(tray));
                        desktop.visible = !options.background;
                        desktop.settings = settings;
                        desktop.builds = builds;
                        desktop.alerts = alerts;
                        desktop.login = login;
                        desktop.updates = updates;
                        desktop.runtime_journal = runtime_journal;
                        Box::new(NativeApp {
                            desktop,
                            activation,
                            epoch: Instant::now(),
                            smoke: options.smoke,
                            background: options.background,
                            smoke_output: options.smoke_output,
                            phase: 0,
                            smoke_flags: app_flags,
                        }) as Box<dyn eframe::App>
                    })
                }),
            )
        });
        window_result(result)?;
        smoke_result(
            options.smoke,
            options.background,
            flags.load(Ordering::Relaxed),
        )
    })();
    if let Some(journal) = &mut journal {
        nonfatal(journal.record(if result.is_ok() {
            Lifecycle::Completed
        } else {
            Lifecycle::Failed
        }));
    }
    result
}

#[cfg(test)]
#[path = "../../tests/support/desktop_native.rs"]
mod tests;

fn verify_bundle(identifier: Option<&str>) -> Result<(), DesktopError> {
    if identifier == Some(crate::bundle::APP_ID) {
        Ok(())
    } else {
        Err(DesktopError::Bundle)
    }
}
