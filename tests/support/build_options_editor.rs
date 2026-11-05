use super::*;
fn key(name: &str) -> JobKey {
    JobKey {
        controller: "https://ci.example/".into(),
        relative_url: format!("job/{name}/"),
    }
}
fn editor() -> BuildOptionsEditor {
    let mut editor = BuildOptionsEditor::default();
    editor.attach(CommandWorker::spawn(Box::new(CredentialVault::with_store(
        keyring_core::mock::Store::new().unwrap(),
    ))));
    editor
}
#[test]
fn guards_invalid_drafts_unavailable_services_and_closed_workers_are_explicit() {
    let mut e = BuildOptionsEditor::default();
    assert!(!e.available());
    assert!(e.is_finished());
    e.join().unwrap();
    e.poll();
    assert!(!e.bind(key("a")));
    assert_eq!(e.confirm_forget(), Ok(false));
    assert_eq!(e.save(), Err(OptionsError::Invalid));
    e.token.push_str("token");
    assert_eq!(e.save(), Err(OptionsError::Unavailable));
    let mut e = editor();
    e.token.push_str("token");
    assert_eq!(e.save(), Err(OptionsError::Unavailable));
    let mut invalid = key("a");
    invalid.relative_url = "../escape/".into();
    assert!(!e.bind(invalid));
    assert_eq!(e.error, Some(OptionsError::Unavailable));
    assert!(e.bind(key("a")));
    e.pending = Some(9);
    assert_eq!(e.save(), Err(OptionsError::Busy));
    assert!(!e.bind(key("b")));
    assert_eq!(e.submit(Command::Forget), Err(OptionsError::Busy));
    e.pending = None;
    e.stop();
    assert_eq!(e.submit(Command::Forget), Err(OptionsError::Unavailable));
    e.join().unwrap();
    let mut e = editor();
    e.worker.as_mut().unwrap().0.stop();
    assert!(e.bind(key("a")));
    assert_eq!(e.error, Some(OptionsError::Worker));
    e.token.push_str("token");
    assert_eq!(e.save(), Err(OptionsError::Worker));
    e.join().unwrap();
    for error in [
        OptionsError::Invalid,
        OptionsError::Storage,
        OptionsError::Worker,
        OptionsError::Busy,
        OptionsError::Unavailable,
    ] {
        assert!(!error.to_string().is_empty());
        let _: &dyn std::error::Error = &error;
    }
}
#[test]
fn stale_inspections_and_failed_mutations_cannot_publish_to_another_identity() {
    let mut e = editor();
    e.bind(key("a"));
    let (send, updates) = std::sync::mpsc::channel();
    e.worker.as_mut().unwrap().1 = updates;
    e.expected = Some(10);
    for (id, controller, mutation, result) in [
        (10, "foreign".to_owned(), false, Ok(true)),
        (9, e.identity.clone().unwrap(), false, Ok(true)),
        (10, e.identity.clone().unwrap(), true, Ok(true)),
    ] {
        send.send(CredentialUpdate {
            id,
            controller,
            mutation,
            result,
        })
        .unwrap();
    }
    e.poll();
    assert_eq!(e.presence, None);
    assert!(e.loading);
    send.send(CredentialUpdate {
        id: 10,
        controller: e.identity.clone().unwrap(),
        mutation: false,
        result: Ok(false),
    })
    .unwrap();
    e.poll();
    assert_eq!(e.presence, Some(false));
    e.pending = Some(11);
    send.send(CredentialUpdate {
        id: 11,
        controller: e.identity.clone().unwrap(),
        mutation: true,
        result: Err(CredentialError::Unavailable),
    })
    .unwrap();
    e.poll();
    assert_eq!(e.error, Some(OptionsError::Storage));
    assert!(!e.busy());
    e.pending = Some(12);
    drop(send);
    e.poll();
    assert_eq!(e.error, Some(OptionsError::Worker));
    assert!(!e.busy());
    e.poll();
    e.stop();
    e.join().unwrap();
}

#[test]
fn editor_errors_and_undo_state_are_cleared_without_prefilling_old_values() {
    use egui_kittest::{Harness, kittest::Queryable};
    let mut editor = editor();
    editor.bind(key("a"));
    editor.token.push_str("invalid\nvalue");
    let mut h = Harness::builder()
        .with_size([900., 900.])
        .build_ui_state(|ui, s: &mut BuildOptionsEditor| s.show(ui.ctx()), editor);
    h.get_by_label("Save build options").click();
    h.run();
    assert!(
        h.query_by_label(&OptionsError::Invalid.to_string())
            .is_some()
    );
    h.state_mut().error = None;
    h.state_mut().identity = None;
    h.state_mut().request_forget();
    assert_eq!(h.state_mut().confirm_forget(), Ok(false));
    h.state_mut().identity = Some(build_options_identity("https://ci.example/", "job/a/").unwrap());
    h.state_mut().request_forget();
    h.state_mut().worker.as_mut().unwrap().0.stop();
    h.run();
    h.get_by_label("Confirm forget build options").click();
    h.run();
    assert_eq!(h.state().error, Some(OptionsError::Worker));
    h.state_mut().stop();
    h.state_mut().join().unwrap();
    let ctx = egui::Context::default();
    let mut text = "fixture-secret".to_owned();
    let mut id = None;
    let mut output = ctx.run_ui(egui::RawInput::default(), |root| {
        egui::CentralPanel::default().show(root, |ui| {
            id = Some(sensitive_field(ui, "Job build token", &mut text, true));
        });
    });
    output.textures_delta.clear();
    let mut state = egui::text_edit::TextEditState::load(&ctx, id.unwrap()).unwrap();
    let current = (
        egui::text::CCursorRange::one(egui::text::CCursor::new(0)),
        String::new(),
    );
    let mut undo = state.undoer();
    undo.add_undo(&(current.0, "old-token".into()));
    assert!(undo.has_undo(&current));
    state.set_undoer(undo);
    state.store(&ctx, id.unwrap());
    let mut output = ctx.run_ui(egui::RawInput::default(), |root| {
        egui::CentralPanel::default().show(root, |ui| {
            sensitive_field(ui, "Job build token", &mut text, true);
        });
    });
    output.textures_delta.clear();
    let state = egui::text_edit::TextEditState::load(&ctx, id.unwrap()).unwrap();
    assert!(!state.undoer().has_undo(&current));
    assert!(!state.undoer().has_redo(&current));
}

#[test]
fn delayed_results_show_presence_and_saving_states_and_chrome_close_clears_drafts() {
    use egui_kittest::{Harness, kittest::Queryable};
    let mut e = editor();
    e.bind(key("a"));
    let (send, receiver) = std::sync::mpsc::channel();
    e.worker.as_mut().unwrap().1 = receiver;
    let mut h = Harness::builder()
        .with_size([1000., 1000.])
        .build_ui_state(|ui, s: &mut BuildOptionsEditor| s.show(ui.ctx()), e);
    h.state_mut().loading = false;
    h.state_mut().key = None;
    h.run();
    assert!(h.query_by_label("Build options unavailable").is_some());
    h.state_mut().key = Some(key("a"));
    h.state_mut().presence = Some(false);
    h.run();
    assert!(h.query_by_label("No saved build options").is_some());
    h.state_mut().token.push_str("fixture-secret");
    h.run();
    h.get_by_label("Save build options").click();
    h.run();
    assert!(h.query_by_label("Saving build options…").is_some());
    let id = h.state().pending.unwrap();
    let identity = h.state().identity.clone().unwrap();
    h.get_by_label("Close window").click();
    h.run();
    assert!(!h.state().open);
    assert!(h.state().token.is_empty());
    send.send(CredentialUpdate {
        id,
        controller: identity.clone(),
        mutation: true,
        result: Ok(true),
    })
    .unwrap();
    h.state_mut().poll();
    assert_eq!(h.state().presence, Some(true));
    h.state_mut().bind(key("a"));
    let id = h.state().expected.unwrap();
    send.send(CredentialUpdate {
        id,
        controller: identity.clone(),
        mutation: false,
        result: Ok(true),
    })
    .unwrap();
    h.state_mut().poll();
    h.run();
    assert!(h.query_by_label("Build options saved").is_some());
    h.get_by_label("Forget build options").click();
    h.run();
    h.get_by_label("Keep build options").click();
    h.run();
    h.get_by_label("Forget build options").click();
    h.run();
    h.get_by_label("Confirm forget build options").click();
    h.run();
    let id = h.state().pending.unwrap();
    send.send(CredentialUpdate {
        id,
        controller: identity,
        mutation: true,
        result: Ok(false),
    })
    .unwrap();
    h.state_mut().poll();
    h.run();
    assert_eq!(h.state().presence, Some(false));
    h.get_by_label("Close build options").click();
    h.run();
    h.state_mut().stop();
    h.state_mut().join().unwrap();
}
