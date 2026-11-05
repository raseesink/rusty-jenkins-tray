use egui_kittest::{Harness, kittest::Queryable};
use rusty_jenkins_tray::{
    credentials::{CredentialError, CredentialVault},
    desktop::authentication::{Authentication, AuthenticationError, CredentialWorker},
    polling::WorkerError,
};
use std::time::{Duration, Instant};
fn wait(auth: &mut Authentication) -> bool {
    let until = Instant::now() + Duration::from_secs(3);
    let mut changed = false;
    while auth.busy() || auth.loading {
        changed |= auth.poll();
        assert!(Instant::now() < until);
        std::thread::yield_now();
    }
    changed
}
fn setup() -> (Authentication, CredentialVault) {
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let mut auth = Authentication::default();
    auth.attach(CredentialWorker::spawn(Box::new(vault.clone())));
    auth.bind(Some("https://ci.example/"));
    wait(&mut auth);
    (auth, vault)
}
#[test]
fn actual_widgets_mask_save_replace_and_confirm_forget() {
    let (auth, vault) = setup();
    let mut harness = Harness::new_ui_state(|ui, state: &mut Authentication| state.show(ui), auth);
    assert!(harness.query_by_label("Anonymous access").is_some());
    harness.get_by_label("Save credentials").click();
    harness.run();
    assert!(
        harness
            .query_by_label("Enter a valid username and API token.")
            .is_some()
    );
    harness.get_by_label("Username").click();
    harness.get_by_label("Username").type_text("user");
    harness.get_by_label("API token").click();
    harness.get_by_label("API token").type_text("private-token");
    harness.run();
    assert!(!format!("{:?}", harness.get_by_label("API token")).contains("private-token"));
    harness.get_by_label("Save credentials").click();
    harness.run();
    assert!(wait(harness.state_mut()));
    harness.run();
    assert_eq!(
        vault.load("https://ci.example/").unwrap().unwrap().token(),
        "private-token"
    );
    assert!(harness.state().token.is_empty());
    assert!(harness.query_by_label("Credentials saved").is_some());
    harness.state_mut().username.push_str("replacement");
    harness.state_mut().token.push_str("replacement-token");
    harness.get_by_label("Discard credential draft").click();
    harness.run();
    assert!(harness.state().token.is_empty());
    harness.get_by_label("Forget credentials").click();
    harness.run();
    harness.get_by_label("Keep credentials").click();
    harness.run();
    assert!(vault.load("https://ci.example/").unwrap().is_some());
    harness.get_by_label("Forget credentials").click();
    harness.run();
    harness.get_by_label("Confirm forget").click();
    harness.run();
    assert!(wait(harness.state_mut()));
    harness.run();
    assert!(vault.load("https://ci.example/").unwrap().is_none());
}
#[test]
fn drafts_bind_to_saved_identity_and_clear_on_submission_and_switch() {
    let (mut auth, vault) = setup();
    auth.username.push_str("user");
    auth.token.push_str("token");
    auth.save().unwrap();
    assert!(auth.busy());
    assert!(!auth.bind(Some("https://other.example/")));
    assert_eq!(auth.save(), Err(AuthenticationError::Busy));
    assert!(auth.username.is_empty() && auth.token.is_empty());
    assert!(wait(&mut auth));
    assert_eq!(auth.presence, Some(true));
    auth.username.push_str("discard");
    auth.token.push_str("discard-token");
    assert!(auth.bind(Some("https://other.example/")));
    assert!(auth.username.is_empty() && auth.token.is_empty());
    wait(&mut auth);
    assert_eq!(auth.presence, Some(false));
    assert!(vault.load("https://ci.example/").unwrap().is_some());
    auth.bind(None);
    assert_eq!(auth.save(), Err(AuthenticationError::NoController));
    assert!(!auth.confirm_forget().unwrap());
    auth.stop();
    auth.join().unwrap();
    let mut disabled = Authentication::default();
    disabled.bind(Some("https://ci.example/"));
    disabled.username.push_str("user");
    disabled.token.push_str("token");
    assert_eq!(
        disabled.save(),
        Err(AuthenticationError::Worker(WorkerError::Closed))
    );
    disabled.stop();
    assert!(disabled.is_finished());
    disabled.join().unwrap();
}
#[test]
fn invalid_draft_and_backend_failures_remain_redacted() {
    let (mut auth, _) = setup();
    auth.username.push_str("bad:user");
    auth.token.push_str("private-token");
    assert_eq!(
        auth.save(),
        Err(AuthenticationError::Credentials(
            CredentialError::InvalidCredentials
        ))
    );
    assert!(auth.token.is_empty());
    for error in [
        AuthenticationError::NoController,
        AuthenticationError::Busy,
        AuthenticationError::Credentials(CredentialError::Unavailable),
        AuthenticationError::Credentials(CredentialError::Corrupt),
        AuthenticationError::Credentials(CredentialError::InvalidCredentials),
        AuthenticationError::Worker(WorkerError::Panicked),
    ] {
        assert!(!error.to_string().contains("private-token"));
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn failed_save_and_forget_do_not_claim_anonymous_or_successful_changes() {
    use rusty_jenkins_tray::{
        credentials::Credentials, desktop::authentication::CredentialBackend,
    };
    struct Fails;
    impl CredentialBackend for Fails {
        fn presence(&mut self, _: &str) -> Result<bool, CredentialError> {
            Ok(true)
        }
        fn save(&mut self, _: &str, _: &Credentials) -> Result<(), CredentialError> {
            Err(CredentialError::Unavailable)
        }
        fn forget(&mut self, _: &str) -> Result<(), CredentialError> {
            Err(CredentialError::Corrupt)
        }
    }
    let mut auth = Authentication::default();
    auth.attach(CredentialWorker::spawn(Box::new(Fails)));
    auth.bind(Some("https://ci.example/"));
    wait(&mut auth);
    let mut harness = Harness::new_ui_state(|ui, state: &mut Authentication| state.show(ui), auth);
    harness.state_mut().username.push_str("user");
    harness.state_mut().token.push_str("token");
    harness.get_by_label("Save credentials").click();
    harness.run();
    assert!(!wait(harness.state_mut()));
    harness.run();
    assert_eq!(harness.state().presence, Some(true));
    assert!(
        harness
            .query_by_label("Unable to access the secure credential store. Try again.")
            .is_some()
    );
    harness.get_by_label("Forget credentials").click();
    harness.run();
    harness.get_by_label("Confirm forget").click();
    harness.run();
    assert!(!wait(harness.state_mut()));
    harness.run();
    assert_eq!(harness.state().presence, Some(true));
}

#[test]
fn absent_and_stopped_workers_show_clear_states_and_synchronous_errors() {
    let disabled = Harness::new_ui_state(
        |ui, state: &mut Authentication| state.show(ui),
        Authentication::default(),
    );
    assert!(disabled.query_by_label("Save credentials").is_none());
    let vault = CredentialVault::with_store(keyring_core::mock::Store::new().unwrap());
    let mut auth = Authentication::default();
    auth.attach(CredentialWorker::spawn(Box::new(vault)));
    let mut harness = Harness::new_ui_state(|ui, state: &mut Authentication| state.show(ui), auth);
    assert!(
        harness
            .query_by_label("Save or select a server to configure authentication.")
            .is_some()
    );
    harness.state_mut().bind(Some("https://ci.example/"));
    harness.run();
    assert!(harness.query_by_label("Checking authentication…").is_some());
    harness.state_mut().stop();
    harness.state_mut().join().unwrap();
    harness.state_mut().bind(Some("https://ci.example/"));
    harness.run();
    assert!(
        harness
            .query_by_label("Authentication unavailable")
            .is_some()
    );
    harness.state_mut().username.push_str("user");
    harness.state_mut().token.push_str("token");
    harness.get_by_label("Save credentials").click();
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
}
