use super::*;
#[test]
fn obsolete_presence_is_skipped_but_mutations_still_drain() {
    for mode in 0..4 {
        let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
        let (commands, requests) = mpsc::channel();
        let (publish, updates) = mpsc::channel();
        let control = Arc::new(Control::default());
        control.latest.store(3, Ordering::Release);
        if mode == 1 {
            control.stop.store(true, Ordering::Release);
        }
        if mode == 3 {
            commands
                .send(Some(Request {
                    id: 1,
                    controller: "https://ci.example/".into(),
                    command: CredentialCommand::Save(Credentials::new("user", "token").unwrap()),
                }))
                .unwrap();
            commands
                .send(Some(Request {
                    id: 2,
                    controller: "https://ci.example/".into(),
                    command: CredentialCommand::Forget,
                }))
                .unwrap();
        }
        commands
            .send(Some(Request {
                id: if mode == 2 { 1 } else { 3 },
                controller: "https://ci.example/".into(),
                command: CredentialCommand::Inspect,
            }))
            .unwrap();
        commands.send(None).unwrap();
        drop(commands);
        work(Box::new(vault), requests, publish, control);
        let messages: Vec<_> = updates.iter().collect();
        assert_eq!(
            messages.len(),
            match mode {
                0 => 1,
                3 => 3,
                _ => 0,
            }
        );
        if mode == 3 {
            assert_eq!(
                messages.iter().map(|u| u.result).collect::<Vec<_>>(),
                vec![Ok(true), Ok(false), Ok(false)]
            );
        }
    }
}
