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
