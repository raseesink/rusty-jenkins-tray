use super::*;
use winreg::enums::REG_DWORD;
struct Operations {
    trace: Vec<&'static str>,
    fail: Option<(&'static str, io::ErrorKind)>,
    value: RegValue<'static>,
}
impl Operations {
    fn new() -> Self {
        Self {
            trace: vec![],
            fail: None,
            value: RegValue {
                vtype: REG_SZ,
                bytes: vec![b'x', 0, 0, 0].into(),
            },
        }
    }
    fn call(&mut self, step: &'static str) -> io::Result<()> {
        self.trace.push(step);
        if let Some((failed, kind)) = self.fail
            && step == failed
        {
            return Err(io::Error::new(kind, "private backend marker"));
        }
        Ok(())
    }
}
impl RegistryOperations for Operations {
    type Key = ();
    fn open(&mut self, path: &str) -> io::Result<()> {
        assert_eq!(path, "fixture-key");
        self.call("open")
    }
    fn create(&mut self, path: &str) -> io::Result<()> {
        assert_eq!(path, "fixture-key");
        self.call("create")
    }
    fn get(&mut self, _: &(), value: &str) -> io::Result<RegValue<'static>> {
        assert_eq!(value, "fixture-value");
        self.call("get")?;
        Ok(RegValue {
            vtype: self.value.vtype.clone(),
            bytes: self.value.bytes.clone(),
        })
    }
    fn set(&mut self, _: &(), name: &str, value: &str) -> io::Result<()> {
        assert_eq!((name, value), ("fixture-value", "replacement"));
        self.call("set")
    }
    fn delete(&mut self, _: &(), name: &str) -> io::Result<()> {
        assert_eq!(name, "fixture-value");
        self.call("delete")
    }
}
#[test]
fn registry_operation_failures_never_become_absence_or_later_writes() {
    let store = RegistryStore {
        path: "fixture-key".into(),
        value: "fixture-value".into(),
    };
    let mut ops = Operations::new();
    assert_eq!(store.read_with(&mut ops), Ok(Some("x".into())));
    assert_eq!(ops.trace, ["open", "get"]);
    for (step, trace) in [("open", vec!["open"]), ("get", vec!["open", "get"])] {
        for kind in [
            io::ErrorKind::NotFound,
            io::ErrorKind::PermissionDenied,
            io::ErrorKind::Other,
        ] {
            let mut ops = Operations::new();
            ops.fail = Some((step, kind));
            assert_eq!(
                store.read_with(&mut ops),
                if kind == io::ErrorKind::NotFound {
                    Ok(None)
                } else {
                    Err(Error::Storage)
                }
            );
            assert_eq!(ops.trace, trace);
        }
    }
    let mut ops = Operations::new();
    ops.value.vtype = REG_DWORD;
    assert_eq!(store.read_with(&mut ops), Err(Error::Storage));
    assert_eq!(ops.trace, ["open", "get"]);
    for value in [Some("replacement"), None] {
        let operation = if value.is_some() { "set" } else { "delete" };
        let mut ops = Operations::new();
        assert_eq!(store.write_with(value, &mut ops), Ok(()));
        assert_eq!(ops.trace, ["create", operation]);
        for step in ["create", operation] {
            let mut ops = Operations::new();
            ops.fail = Some((step, io::ErrorKind::PermissionDenied));
            assert_eq!(store.write_with(value, &mut ops), Err(Error::Storage));
            assert_eq!(
                ops.trace,
                if step == "create" {
                    vec!["create"]
                } else {
                    vec!["create", operation]
                }
            );
        }
    }
}
#[test]
fn isolated_registry_values_round_trip_without_touching_startup() {
    let path = format!(
        r"Software\RustyJenkinsTray\Tests\Login-{}",
        std::process::id()
    );
    let store = RegistryStore {
        path: path.clone(),
        value: LABEL.into(),
    };
    assert_eq!(store.read(), Ok(None));
    store.write(Some("fixture")).unwrap();
    assert_eq!(store.read(), Ok(Some("fixture".into())));
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(&path)
        .unwrap();
    key.set_value("other", &"retained").unwrap();
    store.write(None).unwrap();
    assert_eq!(store.read(), Ok(None));
    assert_eq!(key.get_value::<String, _>("other").unwrap(), "retained");
    assert!(store.write(None).is_err());
    RegKey::predef(HKEY_CURRENT_USER)
        .delete_subkey_all(path)
        .unwrap();
    let _ = RegistryStore::default();
    for value in [
        RegValue {
            vtype: REG_DWORD,
            bytes: vec![0; 4].into(),
        },
        RegValue {
            vtype: REG_SZ,
            bytes: vec![0; MAX_ENTRY as usize + 2].into(),
        },
        RegValue {
            vtype: REG_SZ,
            bytes: vec![0].into(),
        },
        RegValue {
            vtype: REG_SZ,
            bytes: vec![1, 0].into(),
        },
        RegValue {
            vtype: REG_SZ,
            bytes: vec![0, 0, 0, 0].into(),
        },
        RegValue {
            vtype: REG_SZ,
            bytes: vec![0, 216, 0, 0].into(),
        },
    ] {
        assert_eq!(decode(value), Err(Error::Storage));
    }
}
