//! An opt-in release fixture for interaction timing and native framebuffer capture.

use eframe::egui;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use rusty_jenkins_tray::{
    desktop::{
        Desktop, DesktopError, Tray, TrayUpdate, WorkerMonitor, settings::ControllerSettings,
    },
    jenkins::{JobSnapshot, ReadError},
    polling::{PollError, SnapshotSource},
};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
struct Observation {
    initial: JobSnapshot,
    current: Option<JobSnapshot>,
}

struct Source {
    jobs: BTreeMap<String, Observation>,
    polls: usize,
}

impl SnapshotSource for Source {
    fn begin_refresh(&mut self) {
        self.polls += 1;
    }

    fn snapshot(&mut self, _: &str, url: &str) -> Result<JobSnapshot, PollError> {
        let job = &self.jobs[url];
        if self.polls == 1 {
            Ok(job.initial.clone())
        } else {
            job.current
                .clone()
                .ok_or(PollError::Read(ReadError::Http(503)))
        }
    }
}

struct FixtureTray;

impl Tray for FixtureTray {
    fn actions(&mut self) -> Vec<rusty_jenkins_tray::desktop::Action> {
        Vec::new()
    }

    fn update(&mut self, _: TrayUpdate<'_>) -> Result<(), DesktopError> {
        Ok(())
    }
}

fn prepare(settings: &Path, observations: &Path) -> Desktop {
    let settings = ControllerSettings::open(settings).expect("fixture settings");
    let mut configuration = settings.configuration().clone();
    let jobs: BTreeMap<String, Observation> =
        serde_json::from_slice(&fs::read(observations).expect("fixture file"))
            .expect("fixture observations");
    let count = jobs.len();
    configuration.set_automatic_update_checks(false);
    let monitor = WorkerMonitor::spawn(configuration.clone(), Box::new(Source { jobs, polls: 0 }));
    let mut desktop = Desktop::new(configuration, Box::new(monitor), Box::new(FixtureTray));
    desktop.settings = Some(settings);
    let ctx = egui::Context::default();
    let started = Instant::now();
    loop {
        desktop.tick(&ctx, 0);
        if desktop
            .report
            .as_ref()
            .is_some_and(|report| report.jobs.len() == count)
        {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "initial poll");
        thread::sleep(Duration::from_millis(1));
    }
    desktop.action(rusty_jenkins_tray::desktop::Action::Refresh, &ctx);
    let started = Instant::now();
    loop {
        desktop.tick(&ctx, 0);
        if desktop
            .report
            .as_ref()
            .is_some_and(|report| report.jobs.values().any(|job| job.error.is_some()))
        {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "stale poll");
        thread::sleep(Duration::from_millis(1));
    }
    desktop
}

const FRAME: [f32; 2] = [960., 680.];

fn timing(desktop: Desktop, count: usize, layout: &str) {
    let mut harness = Harness::builder()
        .with_size(FRAME)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, desktop: &mut Desktop| desktop.show(ui), desktop);
    harness.run();
    harness.hover_at(egui::pos2(480., 420.));
    harness.run();
    let mut scrolling = Vec::new();
    for index in 0..70 {
        let dy = if index % 20 < 10 { -100. } else { 100. };
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., dy),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
        let start = Instant::now();
        harness.step();
        if index >= 10 {
            scrolling.push(start.elapsed().as_secs_f64() * 1_000.0);
        }
    }
    let mut sorting = Vec::new();
    for index in 0..35 {
        let card_order = if index % 2 == 0 {
            "Latest success"
        } else {
            "Latest failure"
        };
        let position = if layout == "table" {
            harness
                .get_all_by_label_contains("Last success")
                .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
                .expect("sortable Last success header")
                .rect()
                .center()
        } else {
            harness.get_by_role(egui::accesskit::Role::ComboBox).click();
            harness.run();
            harness.get_by_label(card_order).rect().center()
        };
        let events = &mut harness.input_mut().events;
        events.push(egui::Event::PointerMoved(position));
        events.extend([true, false].map(|pressed| egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }));
        let started = Instant::now();
        harness.step();
        if index >= 5 {
            sorting.push(started.elapsed().as_secs_f64() * 1_000.0);
        }
        harness.run();
        if layout == "table" {
            let header = harness.get_by_label("Last success");
            let direction = if index % 2 == 0 {
                egui::accesskit::SortDirection::Descending
            } else {
                egui::accesskit::SortDirection::Ascending
            };
            assert_eq!(
                header.accesskit_node().data().sort_direction(),
                Some(direction)
            );
        } else {
            let selector = harness.get_by_role(egui::accesskit::Role::ComboBox);
            assert_eq!(
                selector.accesskit_node().value().as_deref(),
                Some(card_order)
            );
        }
    }
    println!(
        "{}",
        serde_json::json!({"jobs": count, "layout": layout, "scroll_ms": scrolling, "sort_ms": sorting}),
    );
}

struct Capture {
    desktop: Desktop,
    output: PathBuf,
    painted: usize,
    saved: Arc<AtomicBool>,
    started: Instant,
}

impl eframe::App for Capture {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.desktop.show(ui);
        self.painted += 1;
        if self.painted == 3 {
            let path = self.output.clone();
            let saved = self.saved.clone();
            ui.ctx().request_screenshot(move |image| {
                image::save_buffer(
                    path,
                    image.as_raw(),
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                )
                .expect("fixture screenshot");
                saved.store(true, Ordering::Relaxed);
            });
        }
        if self.saved.load(Ordering::Relaxed) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            assert!(
                self.started.elapsed() < Duration::from_secs(15),
                "screenshot callback"
            );
            ui.ctx().request_repaint();
        }
    }
}

fn capture(desktop: Desktop, path: PathBuf, size: [f32; 2]) {
    eframe::run_native(
        "Rusty Jenkins Tray Release Fixture",
        eframe::NativeOptions {
            renderer: rusty_jenkins_tray::desktop::platform_renderer(),
            viewport: egui::ViewportBuilder::default()
                .with_inner_size(size)
                .with_clamp_size_to_monitor_size(false),
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Capture {
                desktop,
                output: path,
                painted: 0,
                saved: Arc::new(AtomicBool::new(false)),
                started: Instant::now(),
            }))
        }),
    )
    .expect("native fixture renderer");
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [settings, observations, mode, option, ..] = args.as_slice() else {
        panic!(
            "Pass SETTINGS OBSERVATIONS timing LAYOUT or SETTINGS OBSERVATIONS capture PNG [narrow]"
        );
    };
    let desktop = prepare(Path::new(settings), Path::new(observations));
    match mode.to_str() {
        Some("timing") => {
            let count = desktop.report.as_ref().unwrap().jobs.len();
            timing(desktop, count, option.to_str().expect("layout"));
        }
        Some("capture") => capture(
            desktop,
            PathBuf::from(option),
            if args.get(4).is_some_and(|option| option == "narrow") {
                [640., 420.]
            } else {
                FRAME
            },
        ),
        _ => panic!("Unknown fixture mode"),
    }
}
