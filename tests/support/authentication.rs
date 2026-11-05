use super::*;
use egui_kittest::{Harness, kittest::Queryable};
use std::sync::mpsc;
#[test]
fn stale_presence_closure_and_sensitive_widget_history_are_handled() {
    let mut auth = Authentication::default();
    assert!(!auth.poll());
    assert_eq!(
        auth.submit(CredentialCommand::Forget),
        Err(AuthenticationError::NoController)
    );
    auth.bind(Some("https://ci.example/"));
    assert_eq!(
        auth.submit(CredentialCommand::Forget),
        Err(AuthenticationError::Worker(WorkerError::Closed))
    );
    auth.bind(None);
    let vault =
        crate::credentials::CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let (worker, _keep_receiver) = CredentialWorker::spawn(Box::new(vault));
    let (publish, updates) = mpsc::channel();
    auth.attach((worker, updates));
    let mut harness = Harness::new_ui_state(|ui, state: &mut Authentication| state.show(ui), auth);
    assert!(
        harness
            .query_by_label("Save or select a server to configure authentication.")
            .is_some()
    );
    harness.state_mut().bind(Some("https://ci.example/"));
    harness.run();
    let (id, controller) = harness.state().expected.clone().unwrap();
    for (revision, target) in [
        (id - 1, controller.clone()),
        (id, "https://other.example/".into()),
    ] {
        publish
            .send(CredentialUpdate {
                id: revision,
                controller: target,
                mutation: false,
                result: Ok(true),
            })
            .unwrap();
    }
    assert!(!harness.state_mut().poll());
    assert!(harness.state().loading);
    publish
        .send(CredentialUpdate {
            id,
            controller: controller.clone(),
            mutation: false,
            result: Ok(true),
        })
        .unwrap();
    harness.state_mut().poll();
    assert_eq!(harness.state().presence, Some(true));
    harness.state_mut().username.push_str("user");
    harness.state_mut().token.push_str("private-token");
    harness.state_mut().save().unwrap();
    assert_eq!(
        harness.state_mut().submit(CredentialCommand::Forget),
        Err(AuthenticationError::Busy)
    );
    let (id, controller) = harness.state().pending.clone().unwrap();
    publish
        .send(CredentialUpdate {
            id,
            controller,
            mutation: true,
            result: Err(CredentialError::Unavailable),
        })
        .unwrap();
    assert!(!harness.state_mut().poll());
    assert_eq!(harness.state().presence, Some(true));
    harness.state_mut().bind(Some("https://other.example/"));
    drop(publish);
    harness.state_mut().poll();
    harness.state_mut().poll();
    assert_eq!(
        harness.state().error,
        Some(AuthenticationError::Worker(WorkerError::Closed))
    );
    harness.state_mut().stop();
    harness.state_mut().join().unwrap();
    harness.state_mut().bind(Some("https://ci.example/"));
    harness.run();
    harness.get_by_label("Forget credentials").click();
    harness.run();
    harness.get_by_label("Confirm forget").click();
    harness.run();
    assert!(
        harness
            .query_by_label("Credential management stopped unexpectedly. Restart the application.")
            .is_some()
    );
    let context = egui::Context::default();
    let mut text = "secret-token".to_owned();
    let mut id = None;
    let mut output = context.run_ui(egui::RawInput::default(), |root| {
        egui::CentralPanel::default().show(root, |ui| {
            id = Some(sensitive_field(ui, "API token", &mut text, true));
        });
    });
    output.textures_delta.clear();
    let state = egui::text_edit::TextEditState::load(&context, id.unwrap()).unwrap();
    let current = (
        egui::text::CCursorRange::one(egui::text::CCursor::new(0)),
        String::new(),
    );
    let mut seeded = state;
    let mut history = seeded.undoer();
    history.add_undo(&(current.0, String::from("secret-token")));
    assert!(history.has_undo(&current));
    seeded.set_undoer(history);
    seeded.store(&context, id.unwrap());
    let mut output = context.run_ui(egui::RawInput::default(), |root| {
        egui::CentralPanel::default().show(root, |ui| {
            sensitive_field(ui, "API token", &mut text, true);
        });
    });
    output.textures_delta.clear();
    let state = egui::text_edit::TextEditState::load(&context, id.unwrap()).unwrap();
    assert!(!state.undoer().has_undo(&current));
    assert!(!state.undoer().has_redo(&current));
    assert!(!state.undoer().is_in_flux());
}
