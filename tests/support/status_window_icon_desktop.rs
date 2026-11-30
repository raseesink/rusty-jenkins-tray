use super::*;
use std::sync::Arc;

#[test]
fn hidden_tray_advances_all_sixteen_frames_without_resending_the_tooltip() {
    let (mut desktop, monitor, tray) = setup(config());
    let ctx = egui::Context::default();
    desktop.action(Action::Hide, &ctx);
    assert!(!desktop.visible);
    monitor.borrow_mut().updates.push(update(0));
    for phase in 0..16 {
        let ms = phase * 125;
        desktop.tick(&ctx, ms);
        desktop.tick(&ctx, ms + 124);
    }
    assert_eq!(tray.borrow().frames.len(), 16);
    assert_eq!(tray.borrow().tooltips.len(), 1);
    desktop.tick(&ctx, 2000);
    assert_eq!(tray.borrow().frames.last().unwrap().1, 2000);
    desktop.tick(&ctx, 3000);
    assert_eq!(tray.borrow().frames.last().unwrap().1, 3000);
    assert!(!desktop.visible);
}

fn icons(d: &mut Desktop, ctx: &egui::Context, ms: u64) -> Vec<Option<Arc<egui::IconData>>> {
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| d.tick(ui.ctx(), ms));
    output.textures_delta.clear();
    output
        .viewport_output
        .remove(&egui::ViewportId::ROOT)
        .unwrap()
        .commands
        .into_iter()
        .filter_map(|command| {
            if let egui::ViewportCommand::Icon(icon) = command {
                Some(icon)
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn frames_follow_effective_status_independently_and_disable_resets_once() {
    for tray_fails in [false, true] {
        let mut c = config();
        c.set_status_window_icon(true);
        let (mut desktop, monitor, tray) = setup(c);
        tray.borrow_mut().fail = tray_fails;
        monitor.borrow_mut().updates.push(update(0));
        let ctx = egui::Context::default();
        for phase in 0..8 {
            let ms = phase * rusty_jenkins_tray::tray::FRAME_INTERVAL_MS;
            let commands = icons(&mut desktop, &ctx, ms);
            assert_eq!(commands.len(), 1);
            let icon = commands[0].as_ref().unwrap();
            assert_eq!((icon.width, icon.height), (32, 32));
            assert_eq!(
                icon.rgba,
                rusty_jenkins_tray::tray::icon_rgba(desktop.status(), ms)
            );
            assert!(icons(&mut desktop, &ctx, ms + 1).is_empty());
        }
        if tray_fails {
            assert_eq!(desktop.error, Some(DesktopError::Tray));
            assert!(desktop.visible);
        }
        desktop.configuration.set_status_window_icon(false);
        assert!(icons(&mut desktop, &ctx, 1000)[0].is_none());
        assert!(icons(&mut desktop, &ctx, 1125).is_empty());
        desktop.configuration.set_status_window_icon(true);
        desktop.action(Action::Hide, &ctx);
        assert!(icons(&mut desktop, &ctx, 1250)[0].is_some());
        desktop.action(Action::Quit, &ctx);
        assert!(icons(&mut desktop, &ctx, 1375).is_empty());
    }
}

#[test]
fn saved_icon_changes_are_local_and_acknowledgement_controls_health() {
    use rusty_jenkins_tray::{config::ConfigStore, desktop::settings::ControllerSettings};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("settings.json");
    ConfigStore::open(&path)
        .unwrap()
        .update(|c| {
            *c = config();
            Ok(())
        })
        .unwrap();
    let (mut desktop, monitor, _) = setup(config());
    desktop.settings = Some(ControllerSettings::open(&path).unwrap());
    monitor.borrow_mut().updates.push(update(0));
    let ctx = egui::Context::default();
    assert!(icons(&mut desktop, &ctx, 0)[0].is_none());
    let mut h = Harness::new_ui_state(|ui, d: &mut Desktop| d.show(ui), desktop);
    h.get_by_label("Acknowledge build").click_accesskit();
    h.run();
    let report = h.state().report.clone();
    let activity = h.state().activity.clone();
    let status = h.state().status();
    for enabled in [true, false, true] {
        h.state_mut()
            .settings
            .as_mut()
            .unwrap()
            .set_status_window_icon(enabled)
            .unwrap();
        h.state_mut().settings_changed(&ctx);
        let commands = icons(h.state_mut(), &ctx, 0);
        assert_eq!(commands.len(), 1);
        if enabled {
            assert_eq!(
                commands[0].as_ref().unwrap().rgba,
                rusty_jenkins_tray::tray::icon_rgba(status, 0)
            );
        } else {
            assert!(commands[0].is_none());
        }
        assert_eq!(h.state().report, report);
        assert_eq!(h.state().activity, activity);
        assert_eq!(h.state().status(), status);
        assert_eq!(monitor.borrow().refreshes, 0);
    }
    monitor.borrow_mut().updates.push(update(0));
    let _ = icons(h.state_mut(), &ctx, 1);
    assert_eq!(h.state().status(), status);
}

#[test]
fn idle_frames_and_page_navigation_do_not_restart_icon_animation() {
    let mut c = config();
    c.set_status_window_icon(true);
    let (mut desktop, monitor, _) = setup(c);
    let mut initial = update(0);
    initial
        .report
        .jobs
        .values_mut()
        .next()
        .unwrap()
        .snapshot
        .as_mut()
        .unwrap()
        .color = "red".into();
    monitor.borrow_mut().updates.push(initial);
    let ctx = egui::Context::default();
    assert_eq!(icons(&mut desktop, &ctx, 0).len(), 1);
    assert!(!desktop.status().building);
    desktop.action(Action::About, &ctx);
    assert!(icons(&mut desktop, &ctx, 125).is_empty());
    desktop.settings_open = true;
    assert!(icons(&mut desktop, &ctx, 250).is_empty());
    desktop.action(Action::Hide, &ctx);
    assert!(icons(&mut desktop, &ctx, 375).is_empty());
    monitor.borrow_mut().updates.push(update(0));
    let commands = icons(&mut desktop, &ctx, 500);
    assert_eq!(commands.len(), 1);
    assert_eq!(
        commands[0].as_ref().unwrap().rgba,
        rusty_jenkins_tray::tray::icon_rgba(desktop.status(), 500)
    );
}
