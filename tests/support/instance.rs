use super::*;
#[test]
fn ownership_path_failures_stop_before_lock_admission() {
    #[derive(Default)]
    struct Faults {
        at: usize,
        trace: Vec<&'static str>,
        absolute: Option<PathBuf>,
        canonical: Option<PathBuf>,
        metadata: Option<PathBuf>,
    }
    impl Faults {
        fn call(&mut self, name: &'static str) -> io::Result<()> {
            self.trace.push(name);
            if self.trace.len() == self.at {
                Err(io::Error::other("private path marker"))
            } else {
                Ok(())
            }
        }
    }
    impl OwnershipPaths for Faults {
        fn absolute(&mut self, p: &Path) -> io::Result<PathBuf> {
            self.call("absolute")?;
            self.absolute
                .clone()
                .map_or_else(|| NativePaths.absolute(p), Ok)
        }
        fn create_parent(&mut self, p: &Path) -> io::Result<()> {
            self.call("parent")?;
            NativePaths.create_parent(p)
        }
        fn canonicalize(&mut self, p: &Path) -> io::Result<PathBuf> {
            self.call("canonical")?;
            self.canonical
                .clone()
                .map_or_else(|| NativePaths.canonicalize(p), Ok)
        }
        fn metadata(&mut self, p: &Path) -> io::Result<fs::Metadata> {
            self.call("metadata")?;
            NativePaths.metadata(self.metadata.as_deref().unwrap_or(p))
        }
        fn symlink_metadata(&mut self, p: &Path) -> io::Result<fs::Metadata> {
            self.call("symlink")?;
            NativePaths.symlink_metadata(p)
        }
        fn open(&mut self, p: &Path) -> io::Result<File> {
            self.call("open")?;
            NativePaths.open(p)
        }
    }
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    fs::write(&path, "retained").unwrap();
    let trace = [
        "absolute",
        "parent",
        "symlink",
        "canonical",
        "metadata",
        "symlink",
        "open",
    ];
    for at in 1..=trace.len() {
        let mut files = Faults {
            at,
            ..Default::default()
        };
        assert!(matches!(
            InstanceGuard::acquire_with(&path, &mut files),
            Err(InstanceError)
        ));
        assert_eq!(files.trace, trace[..at]);
        assert_eq!(fs::read_to_string(&path).unwrap(), "retained");
        assert!(!path.with_file_name("settings.json.instance.lock").exists());
    }
    for mut files in [
        Faults {
            absolute: Some(directory.path().join("folder/..")),
            ..Default::default()
        },
        Faults {
            canonical: Some(PathBuf::new()),
            metadata: Some(path.clone()),
            ..Default::default()
        },
    ] {
        assert!(matches!(
            InstanceGuard::acquire_with(&path, &mut files),
            Err(InstanceError)
        ));
        assert!(!files.trace.contains(&"open"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "retained");
    }
    let guard = InstanceGuard::acquire_with(&path, &mut Faults::default())
        .unwrap()
        .unwrap();
    assert!(
        InstanceGuard::acquire_with(&path, &mut Faults::default())
            .unwrap()
            .is_none()
    );
    drop(guard);
    let artifact = path.with_file_name("settings.json.instance.lock");
    fs::remove_file(&artifact).unwrap();
    fs::create_dir(&artifact).unwrap();
    assert!(matches!(
        InstanceGuard::acquire_with(&path, &mut Faults::default()),
        Err(InstanceError)
    ));
    let missing = directory.path().join("missing.json");
    let guard = InstanceGuard::acquire_with(&missing, &mut Faults::default())
        .unwrap()
        .unwrap();
    drop(guard);
    assert!(matches!(
        InstanceGuard::acquire_with(
            &missing,
            &mut Faults {
                at: 4,
                ..Default::default()
            }
        ),
        Err(InstanceError)
    ));
    for rejected in [
        directory.path().to_owned(),
        directory.path().join("reserved.instance.lock"),
    ] {
        assert!(matches!(
            InstanceGuard::acquire_with(&rejected, &mut Faults::default()),
            Err(InstanceError)
        ));
    }
    assert!(matches!(
        InstanceGuard::acquire_with(
            &path,
            &mut Faults {
                absolute: Some(PathBuf::from("/")),
                ..Default::default()
            }
        ),
        Err(InstanceError)
    ));
}
#[test]
fn unsupported_os_lock_is_an_error_not_duplicate_or_success() {
    let file = tempfile::tempfile().unwrap();
    assert!(matches!(
        finish_lock(
            file,
            PathBuf::from("unused"),
            Err(TryLockError::Error(io::Error::other("private path")))
        ),
        Err(InstanceError)
    ));
}
