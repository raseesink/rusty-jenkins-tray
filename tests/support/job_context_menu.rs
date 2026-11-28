use super::*;

fn right_click<State>(h: &mut Harness<'_, State>, pos: egui::Pos2) {
    h.input_mut().events.push(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run();
}

#[test]
fn compact_job_context_menu_opens_a_validated_link_without_disclosure() {
    let mut h = navigation_harness();
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    let title = h.get_by_label("Platform / API").rect().center();
    assert!(h.query_by_label("Open console").is_none());
    right_click(&mut h, title);
    assert!(h.query_by_label("Open console").is_some());
    assert!(h.query_by_label("Build details").is_none());
    h.get_by_label("Open console").click_accesskit();
    h.run();
    assert_eq!(h.state().1, ["https://ci.example/job/api/42/console"]);
    assert!(h.query_by_label("Open console").is_none());
}

#[test]
fn keyboard_job_context_menu_confirms_the_observed_build() {
    let (mut h, monitor, started, _release) = build_harness(Ok(()));
    monitor.borrow_mut().updates.push(running_update(63));
    let ctx = h.ctx.clone();
    h.state_mut().tick(&ctx, 0);
    h.get_by_label("Compact view").click_accesskit();
    h.run();
    h.get_all_by_label("Platform / API").next().unwrap().focus();
    h.run();
    h.key_press(egui::Key::Menu);
    h.run();
    for _ in 0..9 {
        if h.get_by_label("Abort build").is_focused() {
            break;
        }
        h.key_press(egui::Key::ArrowDown);
        h.run();
    }
    assert!(h.get_by_label("Abort build").is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label("Abort build #63?").is_some());
    assert!(started.try_recv().is_err());
}

#[test]
fn detailed_job_context_menu_is_additional_and_escape_dismisses_it() {
    let mut h = navigation_harness();
    let title = h.get_by_label("Platform / API").rect().center();
    assert_eq!(h.get_all_by_label("Open project").count(), 1);
    right_click(&mut h, title);
    assert_eq!(h.get_all_by_label("Open project").count(), 2);
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.get_all_by_label("Open project").count(), 1);
    assert!(h.state().1.is_empty());
}
