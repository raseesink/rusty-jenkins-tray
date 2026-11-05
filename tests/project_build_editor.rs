use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    credentials::CredentialVault,
    desktop::{authentication::CommandWorker, build_options::BuildOptionsEditor},
    polling::JobKey,
};
fn target() -> JobKey {
    JobKey {
        controller: "https://ci.example/jenkins/".into(),
        relative_url: "job/team/job/main%2Ffeature/".into(),
    }
}
fn settle(h: &mut Harness<'_, BuildOptionsEditor>) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while h.state().busy() || h.state().loading {
        assert!(std::time::Instant::now() < deadline);
        h.state_mut().poll();
        std::thread::yield_now();
    }
    h.run();
}
#[test]
fn real_widgets_replace_forget_and_clear_masked_drafts_without_configuration_or_network() {
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let mut editor = BuildOptionsEditor::default();
    editor.attach(CommandWorker::spawn(Box::new(vault)));
    assert!(editor.bind(target()));
    let mut h = Harness::builder()
        .with_size([1000., 1100.])
        .build_ui_state(|ui, s: &mut BuildOptionsEditor| s.show(ui.ctx()), editor);
    settle(&mut h);
    assert_eq!(h.state().presence, Some(false));
    h.get_by_label("Job build token").click();
    h.get_by_label("Job build token").type_text("job-secret");
    h.get_by_label("Build cause").click();
    h.get_by_label("Build cause")
        .type_text("Triggered from Tray");
    h.run();
    assert!(h.query_by_label("job-secret").is_none());
    h.get_by_label("Save build options").focus();
    h.run();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    settle(&mut h);
    assert_eq!(h.state().presence, Some(true));
    assert!(h.state().token.is_empty() && h.state().cause.is_empty());
    h.get_by_label("Forget build options").click();
    h.run();
    h.get_by_label("Keep build options").click();
    h.run();
    assert_eq!(h.state().presence, Some(true));
    h.get_by_label("Forget build options").click();
    h.run();
    h.get_by_label("Confirm forget build options").click();
    h.run();
    settle(&mut h);
    assert_eq!(h.state().presence, Some(false));
    h.state_mut().token.push_str("discard secret");
    h.run();
    h.get_by_label("Close build options").click();
    h.run();
    assert!(h.state().token.is_empty());
    h.state_mut().stop();
    h.state_mut().join().unwrap();
}

#[test]
fn control_characters_cannot_be_silently_trimmed_into_a_saved_token() {
    use rusty_jenkins_tray::{
        credentials::build_options_identity, desktop::build_options::OptionsError,
    };
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let mut editor = BuildOptionsEditor::default();
    editor.attach(CommandWorker::spawn(Box::new(vault.clone())));
    editor.bind(target());
    editor.token.push_str("\nsecret");
    editor.cause.push_str("cause");
    assert_eq!(editor.save(), Err(OptionsError::Invalid));
    assert!(editor.token.is_empty() && editor.cause.is_empty());
    assert!(
        vault
            .load_build_options(
                &build_options_identity(&target().controller, &target().relative_url).unwrap()
            )
            .unwrap()
            .is_none()
    );
    editor.stop();
    editor.join().unwrap();
}

#[test]
fn long_job_identity_keeps_editor_controls_reachable_at_minimum_window_size() {
    let mut editor = BuildOptionsEditor::default();
    editor.attach(CommandWorker::spawn(Box::new(CredentialVault::with_store(
        keyring_core::mock::Store::new().unwrap(),
    ))));
    let mut key = target();
    key.relative_url = format!("job/{}/", "long-job-identity-".repeat(150));
    editor.bind(key);
    let mut h = Harness::builder()
        .with_size([640., 420.])
        .build_ui_state(|ui, s: &mut BuildOptionsEditor| s.show(ui.ctx()), editor);
    settle(&mut h);
    h.get_by_label("Close build options").scroll_to_me();
    h.run();
    h.get_by_label("Close build options").click();
    h.run();
    assert!(!h.state().open);
    h.state_mut().stop();
    h.state_mut().join().unwrap();
}
