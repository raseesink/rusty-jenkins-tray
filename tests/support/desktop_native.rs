use super::*;
#[test]
fn platform_renderer_is_shared_by_all_launch_modes() {
    #[cfg(target_os = "windows")]
    let expected = eframe::Renderer::Wgpu;
    #[cfg(not(target_os = "windows"))]
    let expected = eframe::Renderer::Glow;
    assert_eq!(platform_renderer(), expected);
    let directory = tempfile::tempdir().unwrap();
    for smoke in [false, true] {
        for background in [false, true] {
            let options = LaunchOptions {
                configuration: Some(directory.path().join("settings.json")),
                smoke,
                background,
                smoke_output: directory.path().join("captures"),
                ..Default::default()
            };
            assert_eq!(
                run_with(options, &mut |native, _| {
                    assert_eq!(native.renderer, expected);
                    assert_eq!(native.viewport.visible, Some(!background));
                    Err(eframe::Error::AppCreation(Box::new(std::io::Error::other(
                        "isolated initialization failure",
                    ))))
                }),
                Err(DesktopError::Window)
            );
            assert!(
                super::super::instance::InstanceGuard::acquire(
                    &directory.path().join("settings.json")
                )
                .unwrap()
                .is_some(),
                "failed renderer launch releases settings ownership"
            );
        }
    }
}

#[test]
fn native_tray_handlers_queue_actions_and_wake_an_idle_context() {
    let ctx = egui::Context::default();
    let (actions, send_menu, send_tray) = native_action_channel(&ctx);
    send_menu(MenuEvent {
        id: "unknown".into(),
    });
    assert!(actions.try_recv().is_err());
    send_menu(MenuEvent {
        id: "settings".into(),
    });
    send_tray(TrayIconEvent::Click {
        id: "test".into(),
        position: Default::default(),
        rect: Default::default(),
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
    });
    assert_eq!(
        actions.try_iter().collect::<Vec<_>>(),
        [Action::Settings, Action::Open]
    );
    assert!(ctx.has_requested_repaint());
    drop(actions);
    send_menu(MenuEvent { id: "quit".into() });
}

#[test]
fn command_line_and_native_event_decoding() {
    assert_eq!(
        LaunchOptions::parse(vec![]).unwrap(),
        LaunchOptions::default()
    );
    assert!(LaunchOptions::parse(vec!["--smoke".into()]).unwrap().smoke);
    assert_eq!(
        LaunchOptions::parse(vec!["--config".into(), "settings.json".into()])
            .unwrap()
            .configuration,
        Some("settings.json".into())
    );
    for args in [vec!["--config".into()], vec!["--unknown".into()]] {
        assert_eq!(LaunchOptions::parse(args), Err(DesktopError::Arguments));
    }
    for (id, expected) in [
        ("open", Some(Action::Open)),
        ("build-status", Some(Action::DisplayBuildStatus)),
        ("settings", Some(Action::Settings)),
        ("about", Some(Action::About)),
        ("hide", Some(Action::Hide)),
        ("refresh", Some(Action::Refresh)),
        ("quit", Some(Action::Quit)),
        ("unknown", None),
    ] {
        assert_eq!(menu_action(MenuEvent { id: id.into() }), expected);
    }
    for phase in 0..=5 {
        assert_eq!(
            smoke_action(phase),
            match phase {
                1 => Some(Action::Refresh),
                2 => Some(Action::Hide),
                3 => Some(Action::Open),
                4 => Some(Action::Quit),
                _ => None,
            }
        );
    }
    assert_eq!(window_result(Ok(())), Ok(()));
    assert_eq!(
        window_result(Err(eframe::Error::AppCreation(Box::new(
            std::io::Error::other("secret backend")
        )))),
        Err(DesktopError::Window)
    );
    assert_eq!(
        native_result(Err(tray_icon::Error::OsError(std::io::Error::other(
            "secret native"
        )))),
        Err(DesktopError::Tray)
    );
    for button in [MouseButton::Left, MouseButton::Right] {
        let event = TrayIconEvent::Click {
            id: "test".into(),
            position: Default::default(),
            rect: Default::default(),
            button,
            button_state: MouseButtonState::Up,
        };
        assert_eq!(
            click_action(event),
            if button == MouseButton::Left {
                Some(Action::Open)
            } else {
                None
            }
        );
    }
    assert_eq!(smoke_result(true, false, 0), Err(DesktopError::Window));
    assert_eq!(smoke_result(false, false, 0), Ok(()));
    assert_eq!(smoke_result(true, false, 0xffff3f), Ok(()));
    assert_eq!(
        screenshot_result(Err(image::ImageError::IoError(std::io::Error::other(
            "secret path"
        )))),
        Err(DesktopError::Window)
    );
    let image = egui::ColorImage::filled([2, 2], egui::Color32::RED);
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("test.png");
    assert_eq!(save_screenshot(&image, &path), Ok(()));
    assert!(path.exists());
    assert_eq!(
        save_screenshot(&image, temp.path()),
        Err(DesktopError::Window)
    );
    let invalid_settings = temp.path().join("invalid-settings.json");
    std::fs::write(&invalid_settings, b"invalid settings").unwrap();
    let options = LaunchOptions {
        configuration: Some(invalid_settings),
        smoke: false,
        ..Default::default()
    };
    assert_eq!(run(options), Err(DesktopError::Configuration));
    assert_eq!(
        monitor_from_vault(Configuration::default(), Err(CredentialError::Unavailable)).err(),
        Some(DesktopError::Worker)
    );
    let calls = std::cell::Cell::new(0);
    let mut tooltip = |_: &str| {
        calls.set(calls.get() + 1);
        Ok(())
    };
    let update = || TrayUpdate {
        frame: Some((
            BuildStatus {
                result: crate::BuildResult::Unknown,
                building: false,
                stuck: false,
            },
            0,
        )),
        tooltip: Some("Jenkins: Unknown"),
    };
    assert_eq!(
        install_tray_update(
            update(),
            &mut |_, _| Err(tray_icon::Error::NotMainThread),
            &mut tooltip
        ),
        Err(DesktopError::Tray)
    );
    assert_eq!(calls.get(), 0);
    assert_eq!(
        install_tray_update(update(), &mut |_, _| Ok(()), &mut tooltip),
        Ok(())
    );
    assert_eq!(calls.get(), 1);
    assert_eq!(
        install_tray_update(update(), &mut |_, _| Ok(()), &mut |_| Err(
            tray_icon::Error::NotMainThread
        )),
        Err(DesktopError::Tray)
    );
    assert_eq!(
        install_tray_update(
            TrayUpdate {
                frame: None,
                ..update()
            },
            &mut |_, _| panic!("no icon work"),
            &mut tooltip
        ),
        Ok(())
    );
    assert_eq!(calls.get(), 2);
    assert_eq!(
        install_tray_update(
            TrayUpdate {
                tooltip: None,
                ..update()
            },
            &mut |_, _| Ok(()),
            &mut |_| panic!("no tooltip work")
        ),
        Ok(())
    );
    assert_eq!(
        run_with(test_options(), &mut |_, _| Err(eframe::Error::AppCreation(
            Box::new(std::io::Error::other("secret graphics error"))
        ))),
        Err(DesktopError::Window)
    );
}
#[test]
fn framework_success_is_propagated_without_a_native_window() {
    assert_eq!(run_with(test_options(), &mut |_, _| Ok(())), Ok(()));
}
#[test]
fn normal_preparation_uses_real_worker_and_supports_all_monitor_controls() {
    let (configuration, mut monitor, _, _, _) = prepare(&test_options()).unwrap();
    assert!(configuration.servers().is_empty());
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        if !monitor.updates().unwrap().is_empty() {
            break;
        }
        assert!(Instant::now() < until);
        std::thread::yield_now();
    }
    monitor.refresh(&configuration).unwrap();
    monitor.cancel();
    monitor.stop();
    while !monitor.is_finished() {
        assert!(Instant::now() < until);
        std::thread::yield_now();
    }
    monitor.join().unwrap();
    let _ = monitor.updates();
    assert_eq!(monitor.updates(), Err(WorkerError::Closed));
}
struct TestTray;
#[test]
fn smoke_progress_requires_evidence_even_after_delayed_callbacks() {
    assert_eq!(smoke_phase(0, 0, 8_000), 0);
    assert_eq!(smoke_phase(0, 1, 8_000), 1);
    assert_eq!(smoke_phase(1, 1, 12_000), 1);
    assert_eq!(smoke_phase(1, 0x11, 12_000), 2);
    for missing in [2, 0x100, 0x800000] {
        assert_eq!(smoke_phase(2, 0xffff13 & !missing, 13_000), 2);
    }
    assert_eq!(smoke_phase(2, 0xffff13, 13_000), 3);
    for missing in [4, 32] {
        assert_eq!(smoke_phase(3, 0xff37 & !missing, 15_000), 3);
    }
    assert_eq!(smoke_phase(3, 0xff37, 15_000), 4);
    assert_eq!(smoke_phase(4, 0xff3f, 16_000), 4);
    assert_eq!(smoke_phase(5, 0, 1), 5);
    assert_eq!(smoke_phase(0, 0, 20_000), 4);
    assert_eq!(smoke_phase(4, 0, 20_001), 4);
    for count in 0..=16 {
        let seen = ((1_u32 << count) - 1) << 8;
        assert_eq!(
            smoke_elapsed(seen),
            count.min(15) as u64 * crate::tray::FRAME_INTERVAL_MS
        );
    }
    assert_eq!(smoke_elapsed(0x8100), 125);
    for background in [false, true] {
        let required = if background { 0xffff7f } else { 0xffff3f };
        for bit in 0..24 {
            if required & (1 << bit) != 0 {
                assert_eq!(
                    smoke_result(true, background, required & !(1 << bit)),
                    Err(DesktopError::Window)
                );
            }
        }
    }
}
impl Tray for TestTray {
    fn actions(&mut self) -> Vec<Action> {
        Vec::new()
    }
    fn update(&mut self, _: TrayUpdate<'_>) -> Result<(), DesktopError> {
        Ok(())
    }
}
#[test]
fn native_app_logic_runs_without_smoke_and_handles_capture_failures() {
    let (configuration, mut monitor, _, _, _) = prepare(&test_options()).unwrap();
    monitor.stop();
    monitor.join().unwrap();
    let mut harness = egui_kittest::Harness::new_eframe(move |_| NativeApp {
        activation: None,
        background: false,
        desktop: Desktop::new(configuration, Box::new(monitor), Box::new(TestTray)),
        epoch: Instant::now(),
        smoke: false,
        smoke_output: PathBuf::from("target"),
        phase: 0,
        smoke_flags: Arc::new(AtomicU32::new(0)),
    });
    harness.step();
    harness.state_mut().smoke = true;
    harness.state_mut().desktop.report = None;
    harness.state_mut().epoch = Instant::now() - Duration::from_secs(21);
    harness.step();
    assert_eq!(harness.state().phase, 4);
    assert_eq!(
        harness.state().smoke_flags.load(Ordering::Relaxed) & 4,
        0,
        "watchdog shutdown is not evidence of a reopen"
    );
    let flags = Arc::new(AtomicU32::new(0));
    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        capture(ctx, "invalid-image-extension".into(), 1, flags.clone())
    });
    for command in output
        .viewport_output
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .commands
        .drain(..)
    {
        if let egui::ViewportCommand::Screenshot(callback) = command {
            callback.complete(Arc::new(egui::ColorImage::filled(
                [2, 2],
                egui::Color32::RED,
            )));
        }
    }
    output.textures_delta.clear();
    assert_eq!(flags.load(Ordering::Relaxed), 0);
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        capture(
            ctx,
            "target/desktop-capture-test.png".into(),
            1,
            flags.clone(),
        )
    });
    for command in output
        .viewport_output
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .commands
        .drain(..)
    {
        if let egui::ViewportCommand::Screenshot(callback) = command {
            callback.complete(Arc::new(egui::ColorImage::filled(
                [2, 2],
                egui::Color32::RED,
            )));
        }
    }
    output.textures_delta.clear();
    assert_eq!(flags.load(Ordering::Relaxed), 1);
}

#[test]
fn native_owner_consumes_reveal_once_preserves_state_and_ignores_it_after_quit() {
    use super::super::instance::InstanceGuard;
    for failed in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let owner = Arc::new(InstanceGuard::acquire(&path).unwrap().unwrap());
        let (configuration, monitor, _, _, _) = prepare(&LaunchOptions {
            smoke: true,
            ..Default::default()
        })
        .unwrap();
        let mut desktop = Desktop::new(configuration, Box::new(monitor), Box::new(TestTray));
        desktop.visible = false;
        desktop.search = "Retained query".into();
        let observed = owner.clone();
        let smoke_output = root.path().to_owned();
        let mut h = egui_kittest::Harness::new_eframe(move |_| NativeApp {
            desktop,
            activation: Some(owner),
            epoch: Instant::now(),
            smoke: false,
            background: true,
            smoke_output,
            phase: 0,
            smoke_flags: Arc::new(AtomicU32::new(0)),
        });
        let deadline = Instant::now() + Duration::from_secs(3);
        while h.state().desktop.report.is_none() {
            assert!(Instant::now() < deadline);
            h.step();
        }
        let report = h.state().desktop.report.clone();
        let revision = h.state().desktop.expected;
        if failed {
            std::fs::write(
                path.with_file_name("settings.json.instance.open"),
                "retained conflict",
            )
            .unwrap();
        } else {
            InstanceGuard::request_open(&path).unwrap();
        }
        h.step();
        assert!(h.state().desktop.visible);
        assert_eq!(h.state().desktop.search, "Retained query");
        assert_eq!(h.state().desktop.report, report);
        assert_eq!(h.state().desktop.expected, revision);
        assert!(InstanceGuard::acquire(&path).unwrap().is_none());
        h.state_mut().desktop.visible = false;
        h.step();
        assert!(
            !h.state().desktop.visible,
            "consumption or error does not repeat focus"
        );
        if failed {
            assert_eq!(h.state().desktop.error, Some(DesktopError::Activation));
            assert!(h.state().activation.is_none());
            assert_eq!(
                std::fs::read_to_string(path.with_file_name("settings.json.instance.open"))
                    .unwrap(),
                "retained conflict"
            );
        } else {
            h.state_mut()
                .desktop
                .action(Action::Quit, &egui::Context::default());
            InstanceGuard::request_open(&path).unwrap();
            h.step();
            assert!(!h.state().desktop.visible);
            assert!(
                observed.take_open_request().unwrap(),
                "Quit never consumes or acts on reveal"
            );
        }
    }
    assert!(DesktopError::Activation.to_string().contains("reopen"));
}

#[test]
fn queued_tray_quit_wins_over_a_same_callback_reveal_request() {
    struct EventTray(Arc<std::sync::atomic::AtomicBool>);
    impl Tray for EventTray {
        fn actions(&mut self) -> Vec<Action> {
            if self.0.swap(false, Ordering::Relaxed) {
                vec![Action::Quit]
            } else {
                vec![]
            }
        }
        fn update(&mut self, _: TrayUpdate<'_>) -> Result<(), DesktopError> {
            Ok(())
        }
    }
    use super::super::instance::InstanceGuard;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    let owner = Arc::new(InstanceGuard::acquire(&path).unwrap().unwrap());
    let observed = owner.clone();
    let quit = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let source = quit.clone();
    let (configuration, monitor, _, _, _) = prepare(&LaunchOptions {
        smoke: true,
        ..Default::default()
    })
    .unwrap();
    let mut desktop = Desktop::new(
        configuration,
        Box::new(monitor),
        Box::new(EventTray(source)),
    );
    desktop.visible = false;
    let mut h = egui_kittest::Harness::new_eframe(move |_| NativeApp {
        desktop,
        activation: Some(owner),
        epoch: Instant::now(),
        smoke: false,
        background: true,
        smoke_output: PathBuf::from("target"),
        phase: 0,
        smoke_flags: Arc::new(AtomicU32::new(0)),
    });
    InstanceGuard::request_open(&path).unwrap();
    quit.store(true, Ordering::Relaxed);
    h.step();
    assert!(h.state().desktop.quitting);
    assert!(
        !h.state().desktop.visible,
        "pending tray Quit wins before revealing"
    );
    assert!(observed.take_open_request().unwrap());
}
#[test]
fn smoke_logic_drives_each_lifecycle_phase_and_finishes_cleanly() {
    for background in [false, true] {
        let (configuration, mut monitor, _, _, _) = prepare(&LaunchOptions {
            smoke: true,
            configuration: None,
            ..Default::default()
        })
        .unwrap();
        let until = Instant::now() + Duration::from_secs(3);
        let initial = loop {
            if let Some(update) = monitor.updates().unwrap().pop() {
                break update;
            }
            assert!(Instant::now() < until);
            std::thread::yield_now();
        };
        let mut desktop = Desktop::new(configuration, Box::new(monitor), Box::new(TestTray));
        desktop.policy.observe(
            &initial.report,
            &crate::notifications::NotificationSettings::default(),
        );
        desktop.report = Some(initial.report);
        desktop.visible = !background;
        let mut harness = egui_kittest::Harness::new_eframe(move |_| NativeApp {
            activation: None,
            background,
            desktop,
            epoch: Instant::now(),
            smoke: true,
            smoke_output: PathBuf::from("target"),
            phase: 0,
            smoke_flags: Arc::new(AtomicU32::new(0)),
        });
        harness.step();
        if background {
            assert_eq!(harness.state().smoke_flags.load(Ordering::Relaxed) & 64, 64);
            assert_eq!(
                harness.state().smoke_flags.load(Ordering::Relaxed) & 2,
                0,
                "initial hidden startup is not the later hide action"
            );
        }
        for phase in 1..=4 {
            // The headless harness supplies capture acknowledgements; real native smoke
            // obtains them only from successful saved screenshot callbacks.
            let evidence = match phase {
                1 => 1,
                2 => 0x11,
                3 => 0xffff02,
                4 => 36,
                _ => unreachable!(),
            };
            harness
                .state()
                .smoke_flags
                .fetch_or(evidence, Ordering::Relaxed);
            harness.state_mut().epoch = Instant::now() - Duration::from_secs(8);
            harness.step();
            assert_eq!(harness.state().phase, phase);
            if phase == 1 {
                assert_eq!(harness.state().desktop.last_frame.unwrap().1, 15);
                assert_eq!(
                    harness.state().smoke_flags.load(Ordering::Relaxed) & 0xffff00,
                    0
                );
            }
            if phase == 2 {
                assert!(!harness.state().desktop.visible);
                assert_eq!(harness.state().desktop.last_frame.unwrap().1, 0);
                assert_eq!(
                    harness.state().smoke_flags.load(Ordering::Relaxed) & 0xffff00,
                    0x100
                );
            }
        }
        while !harness.state().desktop.closed {
            assert!(Instant::now() < until);
            harness.step();
        }
        assert_eq!(harness.state().desktop.error, None);
    }
}
#[test]
fn final_queued_update_is_delivered_before_closed_error() {
    let (_, mut monitor, _, _, _) = prepare(&test_options()).unwrap();
    monitor.stop();
    monitor.join().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    monitor.updates = receiver;
    let report = crate::polling::Poller::default().refresh(
        &Configuration::default(),
        &mut Fixture,
        &crate::polling::PollControl::default(),
        &|| Duration::ZERO,
    );
    let update = WorkerUpdate {
        request_id: 0,
        checked_at: time::UtcDateTime::UNIX_EPOCH,
        report,
    };
    sender.send(update.clone()).unwrap();
    drop(sender);
    assert_eq!(monitor.updates().unwrap(), vec![update]);
    assert_eq!(monitor.updates(), Err(WorkerError::Closed));
}

fn test_options() -> LaunchOptions {
    let directory = tempfile::tempdir().unwrap();
    LaunchOptions {
        configuration: Some(directory.path().join("unused-settings.json")),
        smoke: false,
        ..Default::default()
    }
}

#[test]
fn default_startup_keeps_the_store_and_missing_location_is_explicit() {
    assert!(matches!(
        prepare_with_directory(&LaunchOptions::default(), None),
        Err(DesktopError::Configuration)
    ));
    let directory = tempfile::tempdir().unwrap();
    let (_, mut monitor, settings, builds, alerts) =
        prepare_with_directory(&LaunchOptions::default(), Some(directory.path().to_owned()))
            .unwrap();
    assert!(builds.is_some());
    assert!(alerts.is_some());
    let mut settings = settings.unwrap();
    settings.name = "Persisted".into();
    settings.url = "https://ci.example/".into();
    settings.save().unwrap();
    monitor.stop();
    monitor.join().unwrap();
    let (configuration, mut monitor, _, _, _) =
        prepare_with_directory(&LaunchOptions::default(), Some(directory.path().to_owned()))
            .unwrap();
    assert_eq!(
        configuration.servers()["https://ci.example/"].display_name,
        "Persisted"
    );
    monitor.stop();
    monitor.join().unwrap();
}

#[test]
fn explicit_smoke_output_and_runtime_identity_requirements_are_validated() {
    let options = LaunchOptions::parse(vec![
        "--require-bundle".into(),
        "--smoke-output".into(),
        "captures".into(),
        "--smoke".into(),
    ])
    .unwrap();
    assert!(options.require_bundle && options.smoke);
    assert_eq!(options.smoke_output, PathBuf::from("captures"));
    for args in [
        vec!["--smoke-output".into()],
        vec!["--smoke-output".into(), "captures".into()],
    ] {
        assert_eq!(LaunchOptions::parse(args), Err(DesktopError::Arguments));
    }
    assert_eq!(verify_bundle(None), Err(DesktopError::Bundle));
    assert_eq!(
        verify_bundle(Some("wrong.identifier")),
        Err(DesktopError::Bundle)
    );
    assert_eq!(verify_bundle(Some(crate::bundle::APP_ID)), Ok(()));
    assert!(crate::bundle::application_identifier().is_none());
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("not-a-directory");
    std::fs::write(&file, b"fixture").unwrap();
    assert_eq!(
        run_with(
            LaunchOptions {
                smoke: true,
                smoke_output: file,
                ..Default::default()
            },
            &mut |_, _| Ok(())
        ),
        Err(DesktopError::Window)
    );
}
#[test]
fn native_tray_offers_display_build_status_in_normal_and_preview_sessions() {
    for preview in [false, true] {
        assert!(tray_menu(!preview, preview).contains(&(
            "build-status",
            "Display build status",
            true,
        )));
    }
}

#[test]
fn tray_preview_menu_identifies_its_open_and_quit_actions() {
    let menu = tray_menu(false, true);
    assert_eq!(menu[0], ("open", "Open Tray Preview", true));
    assert_eq!(menu[2], ("settings", "Settings", false));
    assert_eq!(menu[6], ("quit", "Quit Tray Preview", true));
}

#[test]
fn tray_preview_accepts_only_compatible_launch_options() {
    for suffix in [vec![], vec!["--background", "--require-bundle"]] {
        let args = std::iter::once("--preview-tray")
            .chain(suffix)
            .map(OsString::from)
            .collect();
        let options = LaunchOptions::parse(args).unwrap();
        assert!(!options.smoke);
        assert_eq!(options.background, options.require_bundle);
    }
    for suffix in [
        vec!["--smoke"],
        vec!["--smoke-output", "captures"],
        vec!["--config", "settings.json"],
    ] {
        for preview_first in [false, true] {
            let mut args: Vec<_> = suffix.iter().map(OsString::from).collect();
            args.insert(
                if preview_first { 0 } else { args.len() },
                "--preview-tray".into(),
            );
            assert_eq!(LaunchOptions::parse(args), Err(DesktopError::Arguments));
        }
    }
}

#[test]
fn tray_preview_does_not_claim_the_normal_session_or_create_captures() {
    let directory = tempfile::tempdir().unwrap();
    let path = configuration_path(None, Some(directory.path())).unwrap();
    let held = super::super::instance::InstanceGuard::acquire(&path)
        .unwrap()
        .unwrap();
    std::fs::write(&path, b"unreadable regular settings").unwrap();
    let mut options =
        LaunchOptions::parse(vec!["--preview-tray".into(), "--background".into()]).unwrap();
    options.smoke_output = directory.path().join("captures");
    let (configuration, mut worker, settings, builds, alerts) =
        prepare_with_identity(&options, None, None).unwrap();
    assert!(settings.is_none() && builds.is_none() && alerts.is_none());
    assert_eq!(configuration, fixture_configuration());
    worker.stop();
    worker.join().unwrap();
    let mut launched = false;
    assert_eq!(
        run_with_directory(
            options.clone(),
            Some(directory.path().into()),
            &mut |native, _| {
                assert_eq!(native.viewport.visible, Some(false));
                launched = true;
                Ok(())
            }
        ),
        Ok(())
    );
    assert!(launched);
    assert!(!held.take_open_request().unwrap());
    assert!(!options.smoke_output.exists());
    assert_eq!(std::fs::read(path).unwrap(), b"unreadable regular settings");

    options.require_bundle = true;
    assert!(matches!(
        prepare_with_identity(&options, None, None),
        Err(DesktopError::Bundle)
    ));
    assert_eq!(run(options), Err(DesktopError::Bundle));
}

#[test]
fn tray_preview_runs_elapsed_animation_until_tray_quit() {
    use egui_kittest::kittest::Queryable;
    struct PreviewTray(std::rc::Rc<std::cell::RefCell<Vec<Action>>>);
    impl Tray for PreviewTray {
        fn actions(&mut self) -> Vec<Action> {
            std::mem::take(&mut *self.0.borrow_mut())
        }
        fn update(&mut self, _: TrayUpdate<'_>) -> Result<(), DesktopError> {
            Ok(())
        }
    }
    let actions = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let events = actions.clone();
    let options =
        LaunchOptions::parse(vec!["--preview-tray".into(), "--background".into()]).unwrap();
    let (configuration, monitor, _, _, _) = prepare_with_identity(&options, None, None).unwrap();
    let mut desktop = Desktop::new(
        configuration,
        Box::new(monitor),
        Box::new(PreviewTray(events)),
    );
    desktop.visible = !options.background;
    let mut harness = egui_kittest::Harness::new_eframe(move |_| NativeApp {
        desktop,
        activation: None,
        epoch: Instant::now(),
        smoke: options.smoke,
        background: options.background,
        smoke_output: options.smoke_output,
        phase: 0,
        smoke_flags: Arc::new(AtomicU32::new(0)),
    });
    let deadline = Instant::now() + Duration::from_secs(5);
    while !harness.state().desktop.status().building {
        assert!(Instant::now() < deadline);
        harness.step();
    }
    assert!(!harness.state().desktop.visible);
    #[cfg(target_os = "macos")]
    assert!(
        harness.output().viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .any(|command| matches!(command, egui::ViewportCommand::Visible(false)))
    );
    let frame = |app: &NativeApp| app.desktop.last_frame.unwrap().1;
    // A phase shift of half a cycle remains observable even on slower hosts.
    let before = frame(harness.state());
    harness.state_mut().epoch -= Duration::from_millis(1_000);
    harness.step();
    assert_ne!(frame(harness.state()), before);
    harness.state_mut().epoch -= Duration::from_secs(21);
    actions.borrow_mut().push(
        menu_action(MenuEvent {
            id: "build-status".into(),
        })
        .unwrap(),
    );
    harness.step();
    assert!(harness.state().desktop.visible);
    #[cfg(target_os = "macos")]
    assert!(
        harness.output().viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .any(|command| matches!(command, egui::ViewportCommand::Visible(true)))
    );
    assert!(harness.query_by_label("Build status").is_some());
    assert!(harness.query_by_label("Platform / API").is_some());
    assert!(harness.query_by_label("Platform / Web").is_some());
    assert!(harness.state().desktop.settings.is_none());
    assert!(harness.state().desktop.alerts.is_none());
    assert!(!harness.state().desktop.quitting);
    assert_eq!(harness.state().smoke_flags.load(Ordering::Relaxed), 0);
    actions.borrow_mut().push(Action::Quit);
    harness.step();
    while !harness.state().desktop.closed {
        assert!(Instant::now() < deadline);
        harness.step();
    }
    assert_eq!(harness.state().desktop.error, None);
}

#[test]
fn required_identity_is_checked_before_fixture_preparation() {
    let directory = tempfile::tempdir().unwrap();
    let options = LaunchOptions {
        smoke: true,
        require_bundle: true,
        smoke_output: directory.path().join("captures"),
        ..Default::default()
    };
    assert!(matches!(
        prepare_with_identity(&options, None, None),
        Err(DesktopError::Bundle)
    ));
    let (_, mut monitor, _, _, _) =
        prepare_with_identity(&options, None, Some(crate::bundle::APP_ID.into())).unwrap();
    monitor.stop();
    monitor.join().unwrap();
    assert!(options.smoke_output.is_dir());
}

#[test]
fn instance_admission_precedes_settings_and_keeps_ownership_across_launch() {
    use super::super::instance::InstanceGuard;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let held = InstanceGuard::acquire(&path).unwrap().unwrap();
    std::fs::write(
        &path,
        b"private invalid settings; must not be parsed by duplicate",
    )
    .unwrap();
    for background in [false, true] {
        let options = LaunchOptions {
            configuration: Some(path.clone()),
            background,
            ..Default::default()
        };
        let result = run_with(options, &mut |_, _| panic!("duplicate launched services"));
        assert_eq!(result, Ok(()));
        assert_eq!(held.take_open_request().unwrap(), !background);
    }
    assert!(DesktopError::AlreadyRunning.to_string().contains("tray"));
    let marker = path.with_file_name("settings.json.instance.open");
    std::fs::write(&marker, "retained conflict").unwrap();
    for background in [false, true] {
        assert_eq!(
            run_with(
                LaunchOptions {
                    configuration: Some(path.clone()),
                    background,
                    ..Default::default()
                },
                &mut |_, _| panic!("duplicate started services")
            ),
            if background {
                Ok(())
            } else {
                Err(DesktopError::Activation)
            }
        );
    }
    assert_eq!(
        std::fs::read_to_string(&marker).unwrap(),
        "retained conflict"
    );
    std::fs::remove_file(marker).unwrap();
    drop(held);
    assert!(
        !directory
            .path()
            .join("settings.json.startup-journal")
            .exists()
    );
    std::fs::remove_file(&path).unwrap();
    for background in [false, true] {
        let options = LaunchOptions {
            configuration: Some(path.clone()),
            background,
            ..Default::default()
        };
        assert_eq!(
            run_with(options, &mut |options, _| {
                assert_eq!(options.viewport.visible, Some(!background));
                assert!(InstanceGuard::acquire(&path).unwrap().is_none());
                Err(eframe::Error::AppCreation(Box::new(std::io::Error::other(
                    "fixture graphics failure",
                ))))
            }),
            Err(DesktopError::Window)
        );
        assert!(InstanceGuard::acquire(&path).unwrap().is_some());
    }
    assert!(
        LaunchOptions::parse(vec!["--background".into()])
            .unwrap()
            .background
    );
}

#[test]
fn ownership_failures_are_explicit_and_smoke_ignores_real_instance_ownership() {
    assert_eq!(
        run_with_directory(
            LaunchOptions {
                require_bundle: true,
                background: true,
                ..Default::default()
            },
            None,
            &mut |_, _| panic!("invalid bundle reached services")
        ),
        Err(DesktopError::Bundle)
    );
    assert_eq!(
        run_with_directory(LaunchOptions::default(), None, &mut |_, _| panic!(
            "missing OS settings location reached services"
        )),
        Err(DesktopError::Configuration)
    );
    use super::super::instance::InstanceGuard;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    let artifact = path.with_file_name("settings.json.instance.lock");
    std::fs::create_dir(&artifact).unwrap();
    assert_eq!(
        run_with(
            LaunchOptions {
                configuration: Some(path.clone()),
                ..Default::default()
            },
            &mut |_, _| panic!("lock failure reached services")
        ),
        Err(DesktopError::Instance)
    );
    assert!(DesktopError::Instance.to_string().contains("ownership"));
    std::fs::remove_dir(&artifact).unwrap();
    let _owner = InstanceGuard::acquire(&path).unwrap().unwrap();
    let reached = std::cell::Cell::new(false);
    let result = run_with(
        LaunchOptions {
            configuration: Some(path.clone()),
            smoke: true,
            background: true,
            smoke_output: directory.path().join("captures"),
            ..Default::default()
        },
        &mut |options, _| {
            assert_eq!(options.viewport.visible, Some(false));
            reached.set(true);
            Ok(())
        },
    );
    assert!(reached.get());
    assert_eq!(result, Err(DesktopError::Window)); // The fake framework did not execute smoke frames.
    assert!(!path.exists());
    assert!(
        !directory
            .path()
            .join("settings.json.startup-journal")
            .exists()
    );
    assert_eq!(
        smoke_result(true, true, 0xffff3f),
        Err(DesktopError::Window)
    );
    assert_eq!(smoke_result(true, true, 0xffff7f), Ok(()));
}

#[test]
fn admitted_startup_records_preparation_and_window_outcomes_without_private_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let journal = dir.path().join("settings.json.startup-journal");
    let options = LaunchOptions {
        configuration: Some(path.clone()),
        ..Default::default()
    };
    std::fs::write(&path, "private-invalid-config").unwrap();
    assert_eq!(
        run_with(options.clone(), &mut |_, _| panic!(
            "invalid config launched"
        )),
        Err(DesktopError::Configuration)
    );
    assert_eq!(
        std::fs::read_to_string(&journal).unwrap(),
        "startup\nfailed\n"
    );
    std::fs::remove_file(&path).unwrap();
    assert_eq!(run_with(options.clone(), &mut |_, _| Ok(())), Ok(()));
    assert_eq!(
        std::fs::read_to_string(&journal).unwrap(),
        "startup\nfailed\nstartup\nready\ncompleted\n"
    );
    assert_eq!(
        run_with(options.clone(), &mut |_, _| Err(
            eframe::Error::AppCreation(Box::new(std::io::Error::other("private graphics error")))
        )),
        Err(DesktopError::Window)
    );
    assert!(
        std::fs::read_to_string(&journal)
            .unwrap()
            .ends_with("startup\nready\nfailed\n")
    );
    std::fs::remove_file(&journal).unwrap();
    std::fs::create_dir(&journal).unwrap();
    assert_eq!(run_with(options.clone(), &mut |_, _| Ok(())), Ok(()));
    std::fs::remove_dir(&journal).unwrap();
    assert_eq!(
        run_with(options, &mut |_, _| {
            std::fs::remove_file(&journal).unwrap();
            std::fs::create_dir(&journal).unwrap();
            Ok(())
        }),
        Ok(())
    );
}

#[test]
fn runtime_journal_persists_terminal_desktop_failures_once_during_the_session() {
    use crate::diagnostics::startup::{Lifecycle, StartupJournal, with_runtime_journal};

    struct FailingTray;
    impl Tray for FailingTray {
        fn actions(&mut self) -> Vec<Action> {
            Vec::new()
        }
        fn update(&mut self, _: TrayUpdate<'_>) -> Result<(), DesktopError> {
            Err(DesktopError::Tray)
        }
    }

    let root = tempfile::tempdir().unwrap();
    let settings = root.path().join("settings.json");
    let owner = super::super::instance::InstanceGuard::acquire(&settings)
        .unwrap()
        .unwrap();
    let path = root.path().join("settings.json.startup-journal");
    let mut journal = StartupJournal::start(owner.configuration_path()).unwrap();
    journal.record(Lifecycle::Ready).unwrap();
    let mut monitor = WorkerMonitor::spawn(Configuration::default(), Box::new(Fixture));
    monitor.stop();
    monitor.join().unwrap();
    // The worker can publish an initial report before noticing stop.
    let _ = monitor.updates();
    let mut desktop = Desktop::new(
        Configuration::default(),
        Box::new(monitor),
        Box::new(FailingTray),
    );

    with_runtime_journal(Some(&mut journal), |recorder| {
        desktop.runtime_journal = recorder;
        let ctx = egui::Context::default();
        for elapsed in 0..4 {
            desktop.tick(&ctx, elapsed);
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let persisted = std::fs::read_to_string(&path).unwrap();
            if persisted.ends_with("tray failed\n") {
                assert_eq!(persisted, "startup\nready\nworker failed\ntray failed\n");
                break;
            }
            assert!(Instant::now() < deadline, "{persisted}");
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    journal.record(Lifecycle::Completed).unwrap();
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "startup\nready\nworker failed\ntray failed\ncompleted\n"
    );
}

#[test]
fn runtime_journal_persists_only_accepted_monitoring_failure_runs() {
    use crate::{
        diagnostics::startup::{Lifecycle, RuntimeFailure, StartupJournal, with_runtime_journal},
        jenkins::ReadError,
        polling::{JobKey, JobView, PollError, PollReport},
    };

    struct Reports(std::sync::mpsc::Receiver<WorkerUpdate>);
    impl Monitoring for Reports {
        fn updates(&mut self) -> Result<Vec<WorkerUpdate>, WorkerError> {
            Ok(self.0.try_iter().collect())
        }
        fn refresh(&mut self, _: &Configuration) -> Result<u64, WorkerError> {
            unreachable!()
        }
        fn cancel(&mut self) {}
        fn stop(&mut self) {}
        fn is_finished(&self) -> bool {
            true
        }
        fn join(&mut self) -> Result<(), WorkerError> {
            Ok(())
        }
    }

    fn check_fifo(desktop: &Desktop, path: &Path, expected: &mut String) {
        // A terminal marker passes through the same FIFO, proving that any earlier
        // failure admission reached disk even if the writer ran behind the UI.
        desktop.runtime_journal.record(RuntimeFailure::Worker);
        expected.push_str("worker failed\n");
        let markers = expected
            .lines()
            .filter(|line| *line == "worker failed")
            .count();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let persisted = std::fs::read_to_string(path).unwrap();
            if persisted
                .lines()
                .filter(|line| *line == "worker failed")
                .count()
                == markers
            {
                assert_eq!(persisted, *expected);
                return;
            }
            assert!(
                Instant::now() < deadline,
                "expected {expected:?}, saw {persisted:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    let root = tempfile::tempdir().unwrap();
    let settings = root.path().join("settings.json");
    let owner = super::super::instance::InstanceGuard::acquire(&settings)
        .unwrap()
        .unwrap();
    let path = root.path().join("settings.json.startup-journal");
    let mut journal = StartupJournal::start(owner.configuration_path()).unwrap();
    journal.record(Lifecycle::Ready).unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut desktop = Desktop::new(
        Configuration::default(),
        Box::new(Reports(receiver)),
        Box::new(TestTray),
    );
    let ctx = egui::Context::default();
    let supply = |request_id, cancelled, error: Option<ReadError>, empty| {
        let job = JobView {
            path: vec!["private-job-label".into()],
            snapshot: None,
            last_success: None,
            error: error.map(PollError::Read),
        };
        let jobs = if empty {
            Default::default()
        } else {
            [(
                JobKey {
                    controller: "https://private-controller.invalid/private-context/".into(),
                    relative_url: "job/private-job-path/".into(),
                },
                job,
            )]
            .into()
        };
        sender
            .send(WorkerUpdate {
                request_id,
                checked_at: time::UtcDateTime::now(),
                report: PollReport {
                    started_at: Duration::ZERO,
                    completed_at: Duration::ZERO,
                    cancelled,
                    jobs,
                    tray: crate::aggregate([]),
                },
            })
            .unwrap();
    };
    let failure = Some(ReadError::Http(401));
    let mut expected = String::from("startup\nready\n");
    with_runtime_journal(Some(&mut journal), |recorder| {
        desktop.runtime_journal = recorder;
        for (request, cancelled) in [(1, false), (0, true)] {
            supply(request, cancelled, failure, false);
            desktop.tick(&ctx, 0);
            check_fifo(&desktop, &path, &mut expected);
        }
        supply(0, false, failure, false);
        desktop.tick(&ctx, 0);
        expected.push_str("monitoring read failed\n");
        check_fifo(&desktop, &path, &mut expected);

        // An empty batch, obsolete success, or cancelled success must not re-arm logging.
        for (request, cancelled, empty) in [(0, false, true), (1, false, false), (0, true, false)] {
            supply(request, cancelled, None, empty);
            supply(0, false, failure, false);
            desktop.tick(&ctx, 1);
            check_fifo(&desktop, &path, &mut expected);
        }
        supply(0, false, None, false);
        supply(0, false, Some(ReadError::InvalidPayload), false);
        desktop.tick(&ctx, 1);
    });
    journal.record(Lifecycle::Completed).unwrap();
    expected.push_str("monitoring read failed\ncompleted\n");
    assert_eq!(std::fs::read_to_string(path).unwrap(), expected);
}

#[test]
fn runtime_journal_drains_accepted_records_before_the_terminal_write() {
    use crate::diagnostics::startup::{
        Lifecycle, RuntimeFailure, StartupJournal, with_runtime_journal,
    };

    for storage_fails in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let settings = root.path().join("settings.json");
        let owner = super::super::instance::InstanceGuard::acquire(&settings)
            .unwrap()
            .unwrap();
        let path = root.path().join("settings.json.startup-journal");
        let mut journal = StartupJournal::start(owner.configuration_path()).unwrap();
        journal.record(Lifecycle::Ready).unwrap();
        if storage_fails {
            std::fs::remove_file(&path).unwrap();
            std::fs::create_dir(&path).unwrap();
        }
        let result = with_runtime_journal(Some(&mut journal), |recorder| {
            let mut recorder = recorder;
            recorder.record_report(2, 1, false);
            recorder.record(RuntimeFailure::Tray);
            Err::<(), _>(DesktopError::Window)
        });
        assert_eq!(result, Err(DesktopError::Window));
        if storage_fails {
            assert!(path.is_dir());
            std::fs::remove_dir(&path).unwrap();
        } else {
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "startup\nready\nmonitoring read failed\ntray failed\n"
            );
        }
        journal.record(Lifecycle::Failed).unwrap();
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            "startup\nready\nmonitoring read failed\ntray failed\nfailed\n"
        );
    }
}

#[test]
fn tray_menu_has_recognizable_pages_and_settings_requires_storage() {
    for available in [false, true] {
        assert_eq!(
            tray_menu(available, false),
            [
                ("open", "Open Jenkins", true),
                ("build-status", "Display build status", true),
                ("settings", "Settings", available),
                ("about", "About", true),
                ("hide", "Hide window", true),
                ("refresh", "Refresh", true),
                ("quit", "Quit", true),
            ]
        );
    }
}
