#![cfg(any(target_os = "macos", target_os = "windows"))]

use rusty_jenkins_tray::credentials::{CredentialVault, Credentials};
use std::time::{SystemTime, UNIX_EPOCH};
#[test]
#[ignore = "native contention regression; uses only generated fixture credential entries"]
fn concurrent_native_reads_and_mutations_preserve_immediate_deletion() {
    use rusty_jenkins_tray::credentials::{BuildOptions, build_options_identity};
    use std::sync::{Arc, Barrier};
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let barrier = Arc::new(Barrier::new(3));
    let threads: Vec<_> = (0..3)
        .map(|worker| {
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let vault = CredentialVault::native().unwrap();
                let fresh = CredentialVault::native().unwrap();
                barrier.wait();
                for index in 0..20 {
                    let url = format!(
                        "https://contention-{}-{nonce}-{worker}-{index}.invalid/",
                        std::process::id()
                    );
                    let key = build_options_identity(&url, "job/fixture/").unwrap();
                    struct Cleanup<'a>(&'a CredentialVault, &'a str, &'a str);
                    impl Drop for Cleanup<'_> {
                        fn drop(&mut self) {
                            let _ = self.0.delete(self.1);
                            let _ = self.0.delete_build_options(self.2);
                        }
                    }
                    let _cleanup = Cleanup(&vault, &url, &key);
                    vault
                        .save(&url, &Credentials::new("fixture", "fixture-token").unwrap())
                        .unwrap();
                    assert_eq!(fresh.load(&url).unwrap().unwrap().username(), "fixture");
                    fresh
                        .save_build_options(
                            &key,
                            &BuildOptions::new("fixture-token", "fixture cause").unwrap(),
                        )
                        .unwrap();
                    assert_eq!(
                        vault.load_build_options(&key).unwrap().unwrap().cause(),
                        "fixture cause"
                    );
                    fresh.delete(&url).unwrap();
                    vault.delete_build_options(&key).unwrap();
                    assert!(vault.load(&url).unwrap().is_none());
                    assert!(fresh.load_build_options(&key).unwrap().is_none());
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

#[test]
fn native_provider_can_be_constructed_without_global_defaults() {
    assert!(CredentialVault::native().is_ok());
}

#[test]
#[ignore = "explicit native secure-store smoke test; creates and deletes only a generated test entry"]
fn disposable_native_credentials_survive_a_fresh_provider_and_are_deleted() {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let url = format!(
        "https://native-smoke-{}-{id}.invalid/jenkins/",
        std::process::id()
    );
    let vault = CredentialVault::native().unwrap();
    struct Cleanup<'a>(&'a CredentialVault, &'a str);
    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            let _ = self.0.delete(self.1);
        }
    }
    let _cleanup = Cleanup(&vault, &url);
    assert!(vault.load(&url).unwrap().is_none());
    vault
        .save(
            &url,
            &Credentials::new("native-test-user", "native-test-token").unwrap(),
        )
        .unwrap();
    let fresh = CredentialVault::native().unwrap();
    let pair = fresh.load(&url).unwrap().unwrap();
    assert_eq!(
        (pair.username(), pair.token()),
        ("native-test-user", "native-test-token")
    );
    fresh
        .save(
            &url,
            &Credentials::new("replacement", "replacement-token").unwrap(),
        )
        .unwrap();
    assert_eq!(vault.load(&url).unwrap().unwrap().username(), "replacement");
    fresh.delete(&url).unwrap();
    assert!(vault.load(&url).unwrap().is_none());
    vault.delete(&url).unwrap();
    let upper = url.replace("/jenkins/", "/Team/");
    let lower = url.replace("/jenkins/", "/team/");
    let _upper_cleanup = Cleanup(&vault, &upper);
    let _lower_cleanup = Cleanup(&vault, &lower);
    vault
        .save(&upper, &Credentials::new("upper", "upper-token").unwrap())
        .unwrap();
    assert!(fresh.load(&lower).unwrap().is_none());
    fresh
        .save(&lower, &Credentials::new("lower", "lower-token").unwrap())
        .unwrap();
    assert_eq!(fresh.load(&upper).unwrap().unwrap().token(), "upper-token");
    assert_eq!(vault.load(&lower).unwrap().unwrap().token(), "lower-token");
    fresh.delete(&lower).unwrap();
    assert_eq!(fresh.load(&upper).unwrap().unwrap().username(), "upper");
    vault.delete(&upper).unwrap();
}

#[test]
#[ignore = "explicit native credential-worker smoke; creates and deletes only a generated test entry"]
fn credential_worker_persists_and_forgets_a_disposable_native_entry() {
    use rusty_jenkins_tray::desktop::authentication::{CredentialCommand, CredentialWorker};
    use std::time::Duration;
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let url = format!(
        "https://credential-worker-smoke-{}-{id}.invalid/",
        std::process::id()
    );
    let vault = CredentialVault::native().unwrap();
    struct Cleanup(CredentialVault, String);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = self.0.delete(&self.1);
        }
    }
    let _cleanup = Cleanup(vault.clone(), url.clone());
    let (mut worker, updates) = CredentialWorker::spawn(Box::new(vault.clone()));
    worker
        .request(
            &url,
            CredentialCommand::Save(
                Credentials::new("native-worker-user", "native-worker-token").unwrap(),
            ),
        )
        .unwrap();
    assert_eq!(
        updates
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .result,
        Ok(true)
    );
    assert_eq!(
        CredentialVault::native()
            .unwrap()
            .load(&url)
            .unwrap()
            .unwrap()
            .token(),
        "native-worker-token"
    );
    worker.request(&url, CredentialCommand::Inspect).unwrap();
    assert_eq!(
        updates
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .result,
        Ok(true)
    );
    worker.request(&url, CredentialCommand::Forget).unwrap();
    worker.stop();
    worker.join().unwrap();
    assert_eq!(
        updates
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .result,
        Ok(false)
    );
    assert!(vault.load(&url).unwrap().is_none());
}

#[test]
#[ignore = "explicit native build-options round-trip; creates and deletes only a generated test entry"]
fn disposable_native_job_options_are_independent_and_survive_restart() {
    use rusty_jenkins_tray::credentials::{BuildOptions, build_options_identity};
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let controller = format!(
        "https://build-options-{}-{id}.invalid/jenkins/",
        std::process::id()
    );
    let key = build_options_identity(&controller, "job/Team/job/feature%2Fmain/").unwrap();
    let vault = CredentialVault::native().unwrap();
    struct Cleanup<'a>(&'a CredentialVault, &'a str);
    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            let _ = self.0.delete_build_options(self.1);
        }
    }
    let _cleanup = Cleanup(&vault, &key);
    assert!(vault.load_build_options(&key).unwrap().is_none());
    vault
        .save_build_options(&key, &BuildOptions::new(&"\"".repeat(1024), "").unwrap())
        .unwrap();
    let fresh = CredentialVault::native().unwrap();
    assert_eq!(
        fresh
            .load_build_options(&key)
            .unwrap()
            .unwrap()
            .token()
            .len(),
        1024
    );
    assert!(fresh.load(&controller).unwrap().is_none());
    let other = build_options_identity(&controller, "job/team/job/feature%2Fmain/").unwrap();
    assert!(fresh.load_build_options(&other).unwrap().is_none());
    fresh
        .save_build_options(&key, &BuildOptions::new("", "A native cause ✓").unwrap())
        .unwrap();
    assert_eq!(
        vault.load_build_options(&key).unwrap().unwrap().cause(),
        "A native cause ✓"
    );
    fresh.delete_build_options(&key).unwrap();
    assert!(vault.load_build_options(&key).unwrap().is_none());
}
