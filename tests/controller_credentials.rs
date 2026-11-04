use keyring_core::{CredentialStore, Entry, Error, api::CredentialStoreApi, mock};
use rusty_jenkins_tray::{
    credentials::{ClientError, CredentialError, CredentialVault, Credentials, SERVICE},
    jenkins::ReadError,
};
use std::{
    any::Any,
    collections::HashMap,
    io::{Read, Write},
    net::TcpListener,
    sync::Arc,
    thread,
    time::Duration,
};

fn injected() -> (Arc<mock::Store>, CredentialVault) {
    let store = mock::Store::new().unwrap();
    (store.clone(), CredentialVault::with_store(store))
}

fn error_once(entry: &Entry, error: Error) {
    entry
        .as_any()
        .downcast_ref::<mock::Cred>()
        .unwrap()
        .set_error(error);
}

fn only_entry(store: &mock::Store) -> Entry {
    let mut entries = store
        .search(&HashMap::from([("service", SERVICE)]))
        .unwrap();
    assert_eq!(entries.len(), 1);
    entries.pop().unwrap()
}

struct FailedStore(fn() -> Error);
impl CredentialStoreApi for FailedStore {
    fn vendor(&self) -> String {
        "test".into()
    }
    fn id(&self) -> String {
        "failed-store".into()
    }
    fn build(
        &self,
        _: &str,
        _: &str,
        _: Option<&HashMap<&str, &str>>,
    ) -> keyring_core::Result<Entry> {
        Err((self.0)())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

// Windows Credential Manager target names are case-insensitive. Model that
// storage behavior independently of the vault's identity encoding.
struct CaseInsensitiveStore(Arc<mock::Store>);
impl CredentialStoreApi for CaseInsensitiveStore {
    fn vendor(&self) -> String {
        "case-insensitive test store".into()
    }
    fn id(&self) -> String {
        "case-insensitive".into()
    }
    fn build(
        &self,
        service: &str,
        user: &str,
        modifiers: Option<&HashMap<&str, &str>>,
    ) -> keyring_core::Result<Entry> {
        self.0.build(
            &service.to_ascii_lowercase(),
            &user.to_ascii_lowercase(),
            modifiers,
        )
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn locked() -> Error {
    Error::NoStorageAccess(Box::new(std::io::Error::other("secret-token")))
}
fn failed() -> Error {
    Error::PlatformFailure(Box::new(std::io::Error::other("secret-token")))
}
fn absent() -> Error {
    Error::NoEntry
}

#[test]
fn validates_basic_auth_fields_and_redacts_debug() {
    for (username, token) in [
        ("", "token"),
        ("user", ""),
        (" \t", "token"),
        ("user", "  "),
        ("us:er", "token"),
        ("us\ner", "token"),
        ("user", "to\nken"),
        ("us\0er", "token"),
        ("user", "to\0ken"),
    ] {
        assert_eq!(
            Credentials::new(username, token).err(),
            Some(CredentialError::InvalidCredentials)
        );
    }
    let value = Credentials::new("résumé user", "token-密碼").unwrap();
    assert_eq!(value.username(), "résumé user");
    assert_eq!(value.token(), "token-密碼");
    assert_eq!(format!("{value:?}"), "Credentials([REDACTED])");
    assert_eq!(value.clone().token(), value.token());
}

#[test]
fn stores_replaces_and_deletes_by_normalized_controller_without_global_state() {
    let (store, vault) = injected();
    let canonical = "https://ci.example/jenkins/";
    assert!(vault.load(canonical).unwrap().is_none());
    vault.delete(canonical).unwrap();
    vault
        .save(
            "https://CI.example:443/jenkins",
            &Credentials::new("user", "token").unwrap(),
        )
        .unwrap();
    let reopened = CredentialVault::with_store(store.clone());
    assert_eq!(reopened.load(canonical).unwrap().unwrap().token(), "token");
    vault
        .save(
            canonical,
            &Credentials::new("new-user", "new-token").unwrap(),
        )
        .unwrap();
    let value = reopened.load(canonical).unwrap().unwrap();
    assert_eq!((value.username(), value.token()), ("new-user", "new-token"));
    for other in [
        "http://ci.example/jenkins/",
        "https://ci.example/other/",
        "https://other.example/jenkins/",
    ] {
        assert!(vault.load(other).unwrap().is_none());
    }
    let (_, isolated) = injected();
    assert!(isolated.load(canonical).unwrap().is_none());
    vault.delete(canonical).unwrap();
    vault.delete(canonical).unwrap();
    assert!(reopened.load(canonical).unwrap().is_none());
}

#[test]
fn rejects_unsafe_urls_before_attempting_backend_operations() {
    let store: Arc<CredentialStore> = Arc::new(FailedStore(failed));
    let vault = CredentialVault::with_store(store);
    let pair = Credentials::new("user", "token").unwrap();
    for bad in [
        "broken",
        "file:///tmp/a",
        "https://user:token@ci/",
        "https://ci/?token=secret",
        "https://ci/#token",
    ] {
        assert_eq!(vault.save(bad, &pair), Err(CredentialError::InvalidUrl));
        assert_eq!(vault.load(bad).err(), Some(CredentialError::InvalidUrl));
        assert_eq!(vault.delete(bad), Err(CredentialError::InvalidUrl));
        assert_eq!(
            vault.client(bad, Duration::from_secs(1)).err(),
            Some(ClientError::Credentials(CredentialError::InvalidUrl))
        );
    }
}

#[test]
fn entry_construction_failures_never_masquerade_as_absence() {
    for failure in [failed as fn() -> Error, locked, absent] {
        let vault = CredentialVault::with_store(Arc::new(FailedStore(failure)));
        let url = "https://ci.example/";
        assert_eq!(
            vault.save(url, &Credentials::new("user", "token").unwrap()),
            Err(CredentialError::Unavailable)
        );
        assert_eq!(vault.load(url).err(), Some(CredentialError::Unavailable));
        assert_eq!(vault.delete(url), Err(CredentialError::Unavailable));
        assert_eq!(
            vault.client(url, Duration::from_secs(1)).err(),
            Some(ClientError::Credentials(CredentialError::Unavailable))
        );
    }
}

#[test]
fn backend_errors_are_redacted_and_do_not_silently_succeed() {
    let (store, vault) = injected();
    let url = "https://ci.example/";
    let pair = Credentials::new("user", "token").unwrap();
    vault.save(url, &pair).unwrap();
    let entry = only_entry(&store);
    for error in [
        failed(),
        locked(),
        Error::BadEncoding(b"secret-token".to_vec()),
    ] {
        error_once(&entry, error);
        assert_eq!(vault.load(url).err(), Some(CredentialError::Unavailable));
    }
    error_once(&entry, failed());
    assert_eq!(vault.save(url, &pair), Err(CredentialError::Unavailable));
    error_once(&entry, Error::NoEntry);
    assert_eq!(vault.save(url, &pair), Err(CredentialError::Unavailable));
    error_once(&entry, locked());
    assert_eq!(vault.delete(url), Err(CredentialError::Unavailable));
    error_once(&entry, locked());
    let error = vault.client(url, Duration::from_secs(1)).err().unwrap();
    assert_eq!(
        error,
        ClientError::Credentials(CredentialError::Unavailable)
    );
    assert!(!format!("{error:?}").contains("secret-token"));
    assert_eq!(vault.load(url).unwrap().unwrap().token(), "token");
}

#[test]
fn corrupt_payloads_are_not_treated_as_anonymous_credentials() {
    let (store, vault) = injected();
    let url = "https://ci.example/";
    vault
        .save(url, &Credentials::new("initial", "token").unwrap())
        .unwrap();
    let entry = only_entry(&store);
    for raw in [
        b"not JSON".as_slice(),
        b"\xff",
        br#"{"version":2,"username":"user","token":"secret"}"#,
        br#"{"version":1,"username":"user","token":"secret","password":"secret"}"#,
        br#"{"version":1,"username":"","token":"secret"}"#,
        br#"{"version":1,"username":"us:er","token":"secret"}"#,
        br#"{"version":1,"username":"user","token":"\nsecret"}"#,
    ] {
        entry.set_secret(raw).unwrap();
        assert_eq!(vault.load(url).err(), Some(CredentialError::Corrupt));
        assert_eq!(
            vault.client(url, Duration::from_secs(1)).err(),
            Some(ClientError::Credentials(CredentialError::Corrupt))
        );
    }
    vault
        .save(url, &Credentials::new("fixed", "new-token").unwrap())
        .unwrap();
    assert_eq!(vault.load(url).unwrap().unwrap().username(), "fixed");
}

#[test]
fn clients_use_exact_saved_authentication_or_genuine_anonymous_access() {
    for authentication in [false, true] {
        let (_, vault) = injected();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/jenkins/", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
            }
            let request = String::from_utf8(request).unwrap();
            let authorization = request.lines().find_map(|line| {
                let (key, value) = line.split_once(':')?;
                key.eq_ignore_ascii_case("authorization")
                    .then_some(value.trim())
            });
            assert_eq!(
                authorization,
                if authentication {
                    Some("Basic dXNlcjp0b2tlbg==")
                } else {
                    None
                }
            );
            let body = r#"{"name":"job","color":"blue"}"#;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        if authentication {
            vault
                .save(&base, &Credentials::new("user", "token").unwrap())
                .unwrap();
        }
        let client = vault.client(&base, Duration::from_secs(2)).unwrap();
        assert_eq!(
            client.snapshot(&format!("{base}job/a/")).unwrap().name,
            "job"
        );
        server.join().unwrap();
        assert_eq!(
            vault.client(&base, Duration::ZERO).err(),
            Some(ClientError::Client(ReadError::InvalidTimeout))
        );
    }
}

#[test]
fn path_case_remains_distinct_even_on_a_case_insensitive_secure_store() {
    let backend = mock::Store::new().unwrap();
    let vault = CredentialVault::with_store(Arc::new(CaseInsensitiveStore(backend)));
    let upper = "https://ci.example/Team/";
    let lower = "https://ci.example/team/";
    vault
        .save(
            upper,
            &Credentials::new("upper-user", "upper-token").unwrap(),
        )
        .unwrap();
    assert!(vault.load(lower).unwrap().is_none());
    vault
        .save(
            lower,
            &Credentials::new("lower-user", "lower-token").unwrap(),
        )
        .unwrap();
    assert_eq!(vault.load(upper).unwrap().unwrap().token(), "upper-token");
    assert_eq!(vault.load(lower).unwrap().unwrap().token(), "lower-token");
    vault.delete(lower).unwrap();
    assert_eq!(vault.load(upper).unwrap().unwrap().username(), "upper-user");
}

#[test]
fn native_account_format_is_stable_and_bounded_for_long_controller_urls() {
    let (store, vault) = injected();
    let pair = Credentials::new("user", "token").unwrap();
    vault.save("https://CI.example:443/jenkins", &pair).unwrap();
    let specifiers = only_entry(&store).get_specifiers().unwrap();
    assert_eq!(
        specifiers,
        (
            SERVICE.into(),
            "controller:0362c6d21a868cc47b512c1fb009a95fdd05130d3a640f5b1bc925b444bd2d4a".into()
        )
    );
    let long_url = format!("https://ci.example/{}/", "context".repeat(200));
    vault.save(&long_url, &pair).unwrap();
    assert_eq!(vault.load(&long_url).unwrap().unwrap().token(), "token");
    for entry in store
        .search(&HashMap::from([("service", SERVICE)]))
        .unwrap()
    {
        let (_, account) = entry.get_specifiers().unwrap();
        assert_eq!(account.len(), 75);
    }
}
