#[path = "support/package_fixture.rs"]
mod fixture;
use fixture::*;
use rusty_jenkins_tray::release::{
    Target,
    package::{InspectionError, InspectionStorage, NativeInspectionStorage, PackageReader},
    prepare::{NativePreparationStorage, PreparationStorage},
};
use std::{
    cell::RefCell,
    fs::{self, File},
    io::{self, Cursor},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};

struct Snapshot {
    home: Rc<RefCell<Option<PathBuf>>>,
}
impl InspectionStorage for Snapshot {
    fn directory(&mut self) -> io::Result<tempfile::TempDir> {
        let home = tempfile::tempdir()?;
        *self.home.borrow_mut() = Some(home.path().into());
        Ok(home)
    }
    fn open(&mut self, path: &Path) -> io::Result<Box<dyn PackageReader>> {
        NativeInspectionStorage.open(path)
    }
}
#[test]
fn both_platform_trees_have_exact_app_bytes_and_owned_lifetime() {
    let mut universal = mac();
    universal[1].1 = macho::fat(&universal[1].1);
    for (target, entries, root_name) in [
        (Target::WindowsX64, windows(), "RustyJenkinsTray"),
        (Target::MacArm64, mac(), "Rusty Jenkins Tray.app"),
        (Target::MacArm64, universal, "Rusty Jenkins Tray.app"),
    ] {
        let bytes = zip(&entries);
        let release = signed(&bytes, target);
        let prepared = release
            .prepare_package(
                &mut Cursor::new(&bytes),
                &mut || 1500,
                &AtomicBool::new(false),
            )
            .unwrap();
        assert_eq!(prepared.path().file_name().unwrap(), root_name);
        assert_eq!(prepared.summary().target, target);
        assert_eq!(prepared.summary().version.to_string(), "1.0.0");
        assert!(!format!("{prepared:?}").contains(prepared.path().to_str().unwrap()));
        for (name, data, _) in &entries {
            if name.starts_with("__MACOSX/") || name.ends_with('/') {
                continue;
            }
            let relative = name.strip_prefix(&format!("{root_name}/")).unwrap();
            assert_eq!(fs::read(prepared.path().join(relative)).unwrap(), *data);
        }
        assert!(!prepared.path().parent().unwrap().join("__MACOSX").exists());
        let product = prepared.path().to_owned();
        assert!(product.is_dir());
        drop(prepared);
        assert!(!product.exists());
        assert_eq!(bytes, zip(&entries));
    }
}

#[test]
fn invalid_late_identity_and_unsafe_paths_leave_no_prepared_tree() {
    let mut invalid = mac();
    invalid[2].1 = invalid[2]
        .1
        .iter()
        .copied()
        .map(|b| if b == b'1' { b'2' } else { b })
        .collect();
    let mut traversal = mac();
    traversal.push(("../outside".into(), b"must not escape".to_vec(), 0o644));
    let mut conflict = mac();
    conflict.push((
        "Rusty Jenkins Tray.app/Contents/Info.plist/child".into(),
        vec![],
        0o644,
    ));
    for entries in [invalid, traversal, conflict] {
        let bytes = zip(&entries);
        let home = Rc::new(RefCell::new(None));
        let result = signed(&bytes, Target::MacArm64).prepare_package_with_storage(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &AtomicBool::new(false),
            &mut Snapshot { home: home.clone() },
            &mut NativePreparationStorage,
        );
        assert!(result.is_err());
        assert!(!home.borrow().as_ref().unwrap().exists());
    }
}

struct Faults {
    at: usize,
    calls: usize,
    panic: bool,
    cancel: Option<Rc<AtomicBool>>,
}
impl Faults {
    fn check(&mut self) -> io::Result<()> {
        self.calls += 1;
        if self.calls == self.at {
            if let Some(flag) = &self.cancel {
                flag.store(true, Ordering::Release);
                return Ok(());
            }
            if self.panic {
                panic!("synthetic storage unwind");
            }
            return Err(io::Error::other("private-input-marker"));
        }
        Ok(())
    }
}
impl PreparationStorage for Faults {
    fn directory(&mut self, path: &Path) -> io::Result<()> {
        self.check()?;
        NativePreparationStorage.directory(path)
    }
    fn create(&mut self, path: &Path) -> io::Result<File> {
        self.check()?;
        NativePreparationStorage.create(path)
    }
    fn write(&mut self, file: &mut File, bytes: &[u8]) -> io::Result<()> {
        self.check()?;
        NativePreparationStorage.write(file, bytes)
    }
    fn permissions(&mut self, file: &File, executable: bool) -> io::Result<()> {
        self.check()?;
        NativePreparationStorage.permissions(file, executable)
    }
    fn sync(&mut self, file: &File) -> io::Result<()> {
        self.check()?;
        NativePreparationStorage.sync(file)
    }
}
#[test]
fn every_storage_failure_and_unwind_cleans_private_output() {
    let bytes = zip(&mac());
    let release = signed(&bytes, Target::MacArm64);
    let mut files = Faults {
        at: 0,
        calls: 0,
        panic: false,
        cancel: None,
    };
    let home = Rc::new(RefCell::new(None));
    let prepared = release
        .prepare_package_with_storage(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &AtomicBool::new(false),
            &mut Snapshot { home: home.clone() },
            &mut files,
        )
        .unwrap();
    let count = files.calls;
    drop(prepared);
    assert!(!home.borrow().as_ref().unwrap().exists());
    for at in 1..=count {
        let mut files = Faults {
            at,
            calls: 0,
            panic: false,
            cancel: None,
        };
        let result = release.prepare_package_with_storage(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &AtomicBool::new(false),
            &mut Snapshot { home: home.clone() },
            &mut files,
        );
        assert_eq!(result.unwrap_err(), InspectionError::Io);
        assert!(!home.borrow().as_ref().unwrap().exists());
    }
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut files = Faults {
            at: 6,
            calls: 0,
            panic: true,
            cancel: None,
        };
        let _ = release.prepare_package_with_storage(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &AtomicBool::new(false),
            &mut Snapshot { home: home.clone() },
            &mut files,
        );
    }));
    assert!(result.is_err());
    assert!(!home.borrow().as_ref().unwrap().exists());
}

#[test]
fn cancellation_expiry_and_permissions_remain_truthful() {
    let mut entries = mac();
    entries[1].2 = 0o6755;
    let mut bytes = zip(&entries);
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let entry = archive
        .by_name("Rusty Jenkins Tray.app/Contents/MacOS/rusty-jenkins-tray")
        .unwrap();
    let central = entry.central_header_start() as usize;
    drop(entry);
    drop(archive);
    bytes[central + 38..central + 42].copy_from_slice(&(0o106755u32 << 16).to_le_bytes());
    assert_eq!(
        (u32::from_le_bytes(bytes[central + 38..central + 42].try_into().unwrap()) >> 16) & 0o7000,
        0o6000
    );
    let release = signed(&bytes, Target::MacArm64);
    let prepared = release
        .prepare_package(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &AtomicBool::new(false),
        )
        .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(prepared.path().join("Contents/MacOS/rusty-jenkins-tray"))
                .unwrap()
                .permissions()
                .mode()
                & 0o7777,
            0o755
        );
        assert_eq!(
            fs::metadata(prepared.path().join("Contents/Info.plist"))
                .unwrap()
                .permissions()
                .mode()
                & 0o7777,
            0o644
        );
    }
    drop(prepared);
    let home = Rc::new(RefCell::new(None));
    let cancelled = Rc::new(AtomicBool::new(false));
    let mut files = Faults {
        at: 5,
        calls: 0,
        panic: false,
        cancel: Some(cancelled.clone()),
    };
    assert!(
        release
            .prepare_package_with_storage(
                &mut Cursor::new(&bytes),
                &mut || 1500,
                &cancelled,
                &mut Snapshot { home: home.clone() },
                &mut files
            )
            .is_err()
    );
    assert!(!home.borrow().as_ref().unwrap().exists());
    let mut checks = 0;
    drop(
        release
            .prepare_package(
                &mut Cursor::new(&bytes),
                &mut || {
                    checks += 1;
                    1500
                },
                &AtomicBool::new(false),
            )
            .unwrap(),
    );
    for expiry in 1..=checks {
        let mut seen = 0;
        assert!(
            release
                .prepare_package(
                    &mut Cursor::new(&bytes),
                    &mut || {
                        seen += 1;
                        if seen == expiry { 2000 } else { 1500 }
                    },
                    &AtomicBool::new(false)
                )
                .is_err()
        );
    }
}

#[test]
fn snapshot_read_and_seek_failures_do_not_leak_partial_preparation() {
    use std::{
        cell::Cell,
        io::{Read, Seek, SeekFrom},
    };
    struct Reader {
        inner: Cursor<Vec<u8>>,
        calls: Rc<Cell<usize>>,
        at: usize,
    }
    impl Reader {
        fn check(&self) -> io::Result<()> {
            self.calls.set(self.calls.get() + 1);
            if self.calls.get() == self.at {
                Err(io::Error::other("private-input-marker"))
            } else {
                Ok(())
            }
        }
    }
    impl Read for Reader {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.check()?;
            self.inner.read(b)
        }
    }
    impl Seek for Reader {
        fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
            self.check()?;
            self.inner.seek(p)
        }
    }
    struct Input {
        home: Rc<RefCell<Option<PathBuf>>>,
        calls: Rc<Cell<usize>>,
        at: usize,
    }
    impl InspectionStorage for Input {
        fn directory(&mut self) -> io::Result<tempfile::TempDir> {
            Snapshot {
                home: self.home.clone(),
            }
            .directory()
        }
        fn open(&mut self, path: &Path) -> io::Result<Box<dyn PackageReader>> {
            Ok(Box::new(Reader {
                inner: Cursor::new(fs::read(path)?),
                calls: self.calls.clone(),
                at: self.at,
            }))
        }
    }
    let bytes = zip(&mac());
    let release = signed(&bytes, Target::MacArm64);
    let home = Rc::new(RefCell::new(None));
    let calls = Rc::new(Cell::new(0));
    let mut source = Input {
        home: home.clone(),
        calls: calls.clone(),
        at: 0,
    };
    drop(
        release
            .prepare_package_with_storage(
                &mut Cursor::new(&bytes),
                &mut || 1500,
                &AtomicBool::new(false),
                &mut source,
                &mut NativePreparationStorage,
            )
            .unwrap(),
    );
    let count = calls.get();
    for at in 1..=count {
        calls.set(0);
        source.at = at;
        let result = release.prepare_package_with_storage(
            &mut Cursor::new(&bytes),
            &mut || 1500,
            &AtomicBool::new(false),
            &mut source,
            &mut NativePreparationStorage,
        );
        match result {
            Ok(owner) => {
                assert_eq!(
                    fs::read(owner.path().join("Contents/MacOS/rusty-jenkins-tray")).unwrap(),
                    macho::thin()
                );
                drop(owner);
            }
            Err(error) => assert!(!error.to_string().contains("private-input-marker")),
        }
        assert!(!home.borrow().as_ref().unwrap().exists());
    }
}
