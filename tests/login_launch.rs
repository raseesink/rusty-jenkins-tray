use rusty_jenkins_tray::login::{Backend, Error, FileStore, Platform, Store, Target};
use std::{fs, sync::Arc};
fn target() -> Target {
    Target::new(
        Platform::Mac,
        "/Applications/Rusty & CI.app/Contents/MacOS/rusty-jenkins-tray",
        "/Users/fixture/配置 & settings.json",
    )
    .unwrap()
}
#[test]
fn target_round_trip_preserves_identity_and_never_uses_a_shell() {
    let t = target();
    let text = t.payload();
    assert!(text.contains("Rusty &amp; CI.app"));
    assert!(text.contains("<key>RunAtLoad</key><true/>") && !text.contains("KeepAlive"));
    assert!(
        text.contains("--background")
            && text.contains("--require-bundle")
            && text.contains("--config")
    );
    assert_eq!(Target::recognize(Platform::Mac, &text), Some(t));
    let t = Target::new(
        Platform::Windows,
        r"\\?\C:\Apps\CI tray\rusty-jenkins-tray.exe",
        r"\\?\C:\Users\fixture\settings.json",
    )
    .unwrap();
    assert_eq!(
        t.payload(),
        r#""C:\Apps\CI tray\rusty-jenkins-tray.exe" --background --config "C:\Users\fixture\settings.json""#
    );
    assert_eq!(Target::recognize(Platform::Windows, &t.payload()), Some(t));
    assert!(Target::recognize(Platform::Mac, "foreign").is_none());
    assert!(Target::recognize(Platform::Windows, "foreign").is_none());
}
#[test]
fn unsafe_and_oversized_targets_are_explicit_errors() {
    for (platform, exe, config) in [
        (Platform::Mac, "relative", "/a.json"),
        (
            Platform::Mac,
            "/Applications/A.app/Contents/MacOS/rusty-jenkins-tray",
            "/../a.json",
        ),
        (Platform::Mac, "/a\nsecret", "/a.json"),
        (
            Platform::Mac,
            "/Applications/A.app/Contents/MacOS/rusty-jenkins-tray",
            "/a.INSTANCE.LOCK",
        ),
        (Platform::Windows, r"C:tray.exe", r"C:\a.json"),
        (Platform::Windows, r"C:\tray.exe", r"C:\100%\a.json"),
        (Platform::Windows, r"C:\tray.exe", "C:\\a\".json"),
        (Platform::Windows, r"\\.\tray.exe", r"C:\a.json"),
    ] {
        assert_eq!(Target::new(platform, exe, config), Err(Error::Unsupported));
    }
    assert_eq!(
        Target::new(
            Platform::Windows,
            r"C:\tray.exe",
            &format!("C:\\{}.json", "a".repeat(300))
        ),
        Err(Error::Unsupported)
    );
}
#[test]
fn disposable_registration_is_read_only_until_explicit_mutation_and_compares_expected_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir
        .path()
        .join("LaunchAgents/org.rustyjenkinstray.login.plist");
    let store = Arc::new(FileStore::new(path.clone()));
    let backend = Backend::new(target(), store.clone(), dir.path().join("management"));
    assert_eq!(backend.inspect(), Ok(None));
    assert!(!path.parent().unwrap().exists());
    assert_eq!(backend.change(None, true), Ok(Some(target().payload())));
    assert_eq!(store.read(), Ok(Some(target().payload())));
    fs::write(&path, "foreign").unwrap();
    assert_eq!(
        backend.change(Some(target().payload()), false),
        Err(Error::Conflict)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "foreign");
    assert_eq!(
        backend.change(Some("foreign".into()), true),
        Err(Error::Conflict)
    );
    fs::write(&path, target().payload()).unwrap();
    assert_eq!(backend.change(Some(target().payload()), false), Ok(None));
    assert!(!path.exists());
}

use rusty_jenkins_tray::login::{Command, Service, Status};
use std::{
    sync::{Mutex, mpsc},
    time::{Duration, Instant},
};
fn finish(service: &mut Service) {
    let until = Instant::now() + Duration::from_secs(3);
    while service.busy() {
        assert!(Instant::now() < until);
        service.poll();
        std::thread::yield_now();
    }
}
#[test]
fn explicit_worker_commands_preserve_foreign_and_stale_registrations() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("entry");
    let store = Arc::new(FileStore::new(path.clone()));
    let mut service = Service::new(Backend::new(target(), store, dir.path().join("gate")));
    assert_eq!(service.status, Status::Unknown);
    assert_eq!(service.request(Command::Enable), Err(Error::Conflict));
    service.poll();
    service.request(Command::Check).unwrap();
    assert_eq!(service.request(Command::Check), Err(Error::Busy));
    finish(&mut service);
    assert_eq!(service.status, Status::Missing);
    service.request(Command::Enable).unwrap();
    finish(&mut service);
    assert_eq!(service.status, Status::Current);
    assert_eq!(service.previous(), Some(target()));
    service.request(Command::Disable).unwrap();
    finish(&mut service);
    assert_eq!(service.status, Status::Missing);
    let previous = Target::new(
        Platform::Mac,
        "/Applications/Previous.app/Contents/MacOS/rusty-jenkins-tray",
        "/previous.json",
    )
    .unwrap();
    fs::write(&path, previous.payload()).unwrap();
    service.request(Command::Check).unwrap();
    finish(&mut service);
    assert_eq!(service.status, Status::Other);
    assert_eq!(service.previous(), Some(previous));
    fs::write(&path, "external update").unwrap();
    service.request(Command::Replace).unwrap();
    finish(&mut service);
    assert_eq!(service.error, Some(Error::Conflict));
    assert_eq!(service.status, Status::Unknown);
    service.request(Command::Check).unwrap();
    finish(&mut service);
    assert_eq!(service.status, Status::Foreign);
    assert!(service.previous().is_none());
    for c in [Command::Enable, Command::Disable, Command::Replace] {
        assert_eq!(service.request(c), Err(Error::Conflict));
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "external update");
    service.stop();
    assert_eq!(service.request(Command::Check), Err(Error::Stopped));
    service.join();
}
struct DelayedStore {
    value: Mutex<Option<String>>,
    entered: mpsc::Sender<()>,
    wait: Mutex<mpsc::Receiver<()>>,
    panic: bool,
}
impl Store for DelayedStore {
    fn read(&self) -> Result<Option<String>, Error> {
        Ok(self.value.lock().unwrap().clone())
    }
    fn write(&self, value: Option<&str>) -> Result<(), Error> {
        self.entered.send(()).unwrap();
        self.wait
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        if self.panic {
            panic!("fixture failure")
        };
        *self.value.lock().unwrap() = value.map(str::to_owned);
        Ok(())
    }
}
#[test]
fn accepted_changes_finish_after_stop_and_panics_remain_unknown() {
    for panic in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (entered, started) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let store = Arc::new(DelayedStore {
            value: Mutex::new(None),
            entered,
            wait: Mutex::new(wait),
            panic,
        });
        let mut service = Service::new(Backend::new(target(), store, dir.path().join("gate")));
        service.request(Command::Check).unwrap();
        finish(&mut service);
        service.request(Command::Enable).unwrap();
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        service.poll();
        assert!(!service.is_finished());
        service.stop();
        assert_eq!(service.request(Command::Check), Err(Error::Stopped));
        release.send(()).unwrap();
        finish(&mut service);
        assert_eq!(
            service.error,
            if panic { Some(Error::Worker) } else { None }
        );
        assert_eq!(
            service.status,
            if panic {
                Status::Unknown
            } else {
                Status::Current
            }
        );
        service.join();
    }
}

#[test]
fn registration_bounds_parser_limits_and_windows_unc_are_exact() {
    let t = Target::new(
        Platform::Windows,
        r"\\?\UNC\server\share\tray.exe",
        r"\\server\share\配置.json",
    )
    .unwrap();
    assert!(t.payload().starts_with(r#""\\server\share\tray.exe""#));
    assert_eq!(Target::recognize(Platform::Windows, &t.payload()), Some(t));
    for (exe, config) in [
        (
            "/A'\"<>&.app/Contents/MacOS/rusty-jenkins-tray",
            "/config'\"<>&.json",
        ),
        ("/A.app/Contents/MacOS/rusty-jenkins-tray", "/plain.json"),
    ] {
        let t = Target::new(Platform::Mac, exe, config).unwrap();
        assert_eq!(
            Target::recognize(Platform::Mac, &t.payload()),
            Some(t.clone())
        );
        assert!(
            Target::recognize(Platform::Mac, &t.payload().replace("&apos;", "&unknown;")).is_none()
                || !t.payload().contains("&apos;")
        );
    }
    assert_eq!(
        Target::new(
            Platform::Mac,
            &format!(
                "/{}.app/Contents/MacOS/rusty-jenkins-tray",
                "&".repeat(4000)
            ),
            "/c.json"
        ),
        Err(Error::Unsupported)
    );
    for platform in [Platform::Mac, Platform::Windows] {
        assert!(Target::new(platform, "", "a").is_err());
    }
    let prefix = r"C:\tray.exe";
    let fixed = Target::new(Platform::Windows, prefix, r"C:\x")
        .unwrap()
        .payload()
        .encode_utf16()
        .count();
    let exact = format!("C:\\x{}", "x".repeat(260 - fixed));
    let target = Target::new(Platform::Windows, prefix, &exact).unwrap();
    assert_eq!(target.payload().encode_utf16().count(), 260);
    assert!(Target::new(Platform::Windows, prefix, &format!("{exact}x")).is_err());
    for e in [
        Error::Unsupported,
        Error::Unavailable,
        Error::Storage,
        Error::Conflict,
        Error::Busy,
        Error::Stopped,
        Error::Worker,
    ] {
        assert!(!format!("{e} {e:?}").contains("private-token"));
    }
}
#[test]
fn file_storage_refuses_unsafe_content_and_global_mutations_serialize() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("entry");
    let store = Arc::new(FileStore::new(path.clone()));
    let gate = dir.path().join("gate");
    let backend = Backend::new(target(), store.clone(), gate.clone());
    let _held = rusty_jenkins_tray::desktop::instance::InstanceGuard::acquire(&gate)
        .unwrap()
        .unwrap();
    assert_eq!(backend.change(None, true), Err(Error::Busy));
    assert!(!path.exists());
    drop(_held);
    fs::write(
        &path,
        vec![b'x'; rusty_jenkins_tray::login::MAX_ENTRY as usize + 1],
    )
    .unwrap();
    assert_eq!(store.read(), Err(Error::Storage));
    fs::write(&path, [255]).unwrap();
    assert_eq!(store.read(), Err(Error::Storage));
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(store.read(), Err(Error::Storage));
    fs::remove_dir(&path).unwrap();
    let parent = dir.path().join("file");
    fs::write(&parent, b"fixture").unwrap();
    assert_eq!(
        FileStore::new(dir.path().join("missing/nested/entry")).read(),
        Ok(None)
    );
    assert_eq!(
        FileStore::new(parent.join("missing/nested/entry")).read(),
        Err(Error::Storage)
    );
    let broken = FileStore::new(parent.join("entry"));
    assert!(broken.read().is_err());
    assert!(broken.write(Some("value")).is_err());
    assert!(broken.write(None).is_err());
    let invalid_gate = Backend::new(target(), store.clone(), parent.join("gate"));
    assert_eq!(invalid_gate.change(None, true), Err(Error::Storage));
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let original = dir.path().join("original");
        fs::write(&original, b"protected").unwrap();
        symlink(&original, &path).unwrap();
        assert_eq!(store.read(), Err(Error::Storage));
        fs::remove_file(&path).unwrap();
        fs::write(&path, b"fixture").unwrap();
        let permissions = fs::metadata(&path).unwrap().permissions();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o0)).unwrap();
        let result = store.read();
        fs::set_permissions(&path, permissions).unwrap();
        assert_eq!(result, Err(Error::Storage));
    }
}
#[test]
fn readback_must_match_and_disabling_requires_the_current_target() {
    struct Ignore;
    impl Store for Ignore {
        fn read(&self) -> Result<Option<String>, Error> {
            Ok(None)
        }
        fn write(&self, _: Option<&str>) -> Result<(), Error> {
            Ok(())
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let backend = Backend::new(target(), Arc::new(Ignore), dir.path().join("gate"));
    assert_eq!(backend.change(None, false), Err(Error::Conflict));
    assert_eq!(backend.change(None, true), Err(Error::Conflict));
}

#[test]
fn incomplete_and_modified_registration_formats_are_not_adopted() {
    let text = target().payload();
    for bad in [
        text.trim_end().to_owned(),
        text.replace("--background", "--unknown"),
        text.replace("Rusty &amp;", "Rusty &bad;"),
        text.replace("配置 &amp;", "配置 &bad;"),
        text.replace("/Applications/", "relative/"),
    ] {
        assert!(Target::recognize(Platform::Mac, &bad).is_none());
    }
    let windows = Target::new(Platform::Windows, r"C:\tray.exe", r"C:\settings.json")
        .unwrap()
        .payload();
    for bad in [
        windows.trim_end_matches('"').into(),
        windows.replace("--background", "--unknown"),
        windows.replace(r"C:\tray", r"relative\tray"),
        windows.replace(r"C:\tray", r"\\?\C:\tray"),
    ] {
        assert!(Target::recognize(Platform::Windows, &bad).is_none());
    }
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(FileStore::new(dir.path().join("entry")));
    let mut s = Service::new(Backend::new(target(), store, dir.path().join("gate")));
    assert!(s.previous().is_none());
    s.request(Command::Check).unwrap();
    finish(&mut s);
    assert!(s.previous().is_none());
}
#[test]
fn backend_read_failures_before_and_after_mutation_are_not_success() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Fails {
        reads: AtomicUsize,
        fail: usize,
        value: Mutex<Option<String>>,
    }
    impl Store for Fails {
        fn read(&self) -> Result<Option<String>, Error> {
            if self.reads.fetch_add(1, Ordering::SeqCst) == self.fail {
                Err(Error::Storage)
            } else {
                Ok(self.value.lock().unwrap().clone())
            }
        }
        fn write(&self, value: Option<&str>) -> Result<(), Error> {
            *self.value.lock().unwrap() = value.map(str::to_owned);
            Ok(())
        }
    }
    let dir = tempfile::tempdir().unwrap();
    for fail in [0, 1] {
        let backend = Backend::new(
            target(),
            Arc::new(Fails {
                reads: AtomicUsize::new(0),
                fail,
                value: Mutex::new(None),
            }),
            dir.path().join("gate"),
        );
        assert_eq!(backend.change(None, true), Err(Error::Storage));
    }
    assert_eq!(
        FileStore::new(std::path::PathBuf::new()).write(Some("value")),
        Err(Error::Storage)
    );
    let path = dir.path().join("directory");
    fs::create_dir(&path).unwrap();
    assert_eq!(
        FileStore::new(path).write(Some("value")),
        Err(Error::Storage)
    );
}

#[test]
fn review_rejects_windows_namespace_aliases_before_stripping_extended_prefixes() {
    for component in [
        "", " Apps", "Apps.", "Apps ", "CON", "nul.txt", "COM1", "LPT9.foo", "COM¹", "LPT³",
        "CON .txt",
    ] {
        let executable = format!(r"\\?\C:\{component}\tray.exe");
        assert_eq!(
            Target::new(Platform::Windows, &executable, r"C:\settings.json"),
            Err(Error::Unsupported),
            "{component} must not be reinterpreted in the ordinary Win32 namespace"
        );
    }
}
#[test]
fn review_rejects_xml_forbidden_characters_in_mac_targets() {
    for ch in ['\u{fffe}', '\u{ffff}'] {
        assert_eq!(
            Target::new(
                Platform::Mac,
                "/Applications/Tray.app/Contents/MacOS/rusty-jenkins-tray",
                &format!("/settings{ch}.json")
            ),
            Err(Error::Unsupported)
        );
    }
}
