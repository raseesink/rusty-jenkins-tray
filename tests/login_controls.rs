use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use rusty_jenkins_tray::{
    desktop::login_controls::Panel,
    login::{Backend, Error, FileStore, Platform, Service, Status, Target},
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
fn panel(path: &std::path::Path) -> Panel {
    let t = Target::new(
        Platform::Mac,
        "/Applications/Tray.app/Contents/MacOS/rusty-jenkins-tray",
        "/settings.json",
    )
    .unwrap();
    Panel::new(Ok(Service::new(Backend::new(
        t,
        Arc::new(FileStore::new(path.to_owned())),
        path.with_file_name("gate"),
    ))))
}
fn settle(h: &mut Harness<'_, Panel>) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while h.state().service.as_ref().unwrap().busy() {
        assert!(Instant::now() < deadline);
        h.state_mut().service.as_mut().unwrap().poll();
        std::thread::yield_now();
    }
    h.run();
}
#[test]
fn widgets_require_explicit_inspection_and_confirmation() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("entry");
    let mut h = Harness::new_ui_state(|ui, p: &mut Panel| p.show(ui), panel(&path));
    assert!(!path.exists());
    assert!(
        h.get_by_label("Enable login launch")
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label("Check login launch").click();
    h.run();
    settle(&mut h);
    assert_eq!(h.state().service.as_ref().unwrap().status, Status::Missing);
    h.get_by_label("Enable login launch").click_accesskit();
    h.run();
    settle(&mut h);
    assert!(path.exists());
    assert!(
        h.query_by_label("Configured for login with this app and settings.")
            .is_some()
    );
    h.get_by_label("Disable login launch").click();
    h.run();
    settle(&mut h);
    assert!(!path.exists());
    let old = Target::new(
        Platform::Mac,
        "/Applications/Old.app/Contents/MacOS/rusty-jenkins-tray",
        "/old.json",
    )
    .unwrap();
    std::fs::write(&path, old.payload()).unwrap();
    h.get_by_label("Check login launch").click();
    h.run();
    settle(&mut h);
    h.get_by_label("Replace login launch").click();
    h.run();
    assert!(h.query_by_label("Confirm login replacement").is_some());
    h.get_by_label("Keep existing login launch").click();
    h.run();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), old.payload());
    h.get_by_label("Replace login launch").click();
    h.run();
    h.get_by_label("Confirm login replacement")
        .click_accesskit();
    h.run();
    settle(&mut h);
    assert_eq!(h.state().service.as_ref().unwrap().status, Status::Current);
}
#[test]
fn unavailable_panel_is_clear_and_does_not_offer_registration() {
    let mut h = Harness::new_ui_state(
        |ui, p: &mut Panel| p.show(ui),
        Panel::new(Err(Error::Unavailable)),
    );
    assert!(
        h.query_by_label_contains("Login launch is unavailable")
            .is_some()
    );
    assert!(h.query_by_label("Enable login launch").is_none());
    h.state_mut().dismiss();
}

#[test]
fn panel_shows_foreign_storage_errors_and_disables_stale_replacement() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("entry");
    std::fs::write(&path, "foreign").unwrap();
    let mut h = Harness::new_ui_state(|ui, p: &mut Panel| p.show(ui), panel(&path));
    h.get_by_label("Check login launch").click();
    h.run();
    settle(&mut h);
    assert!(
        h.query_by_label("Unrecognized login entry. It will not be changed by this app.")
            .is_some()
    );
    assert!(
        h.get_by_label("Enable login launch")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        h.get_by_label("Disable login launch")
            .accesskit_node()
            .is_disabled()
    );
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    h.get_by_label("Check login launch").click();
    h.run();
    settle(&mut h);
    assert!(h.query_by_label(&Error::Storage.to_string()).is_some());
    std::fs::remove_dir(&path).unwrap();
    let old = Target::new(
        Platform::Mac,
        "/Applications/Old.app/Contents/MacOS/rusty-jenkins-tray",
        "/old.json",
    )
    .unwrap();
    std::fs::write(&path, old.payload()).unwrap();
    h.get_by_label("Check login launch").click();
    h.run();
    settle(&mut h);
    h.get_by_label("Replace login launch").click();
    h.run();
    let different = Target::new(
        Platform::Mac,
        "/Applications/Different.app/Contents/MacOS/rusty-jenkins-tray",
        "/different.json",
    )
    .unwrap();
    std::fs::write(&path, different.payload()).unwrap();
    h.get_by_label("Check login launch").click();
    h.run();
    settle(&mut h);
    assert!(
        h.get_by_label("Confirm login replacement")
            .accesskit_node()
            .is_disabled()
    );
    h.state_mut().dismiss();
    h.run();
    assert!(h.query_by_label("Confirm login replacement").is_none());
}
