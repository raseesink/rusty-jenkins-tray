use super::*;
use winreg::enums::REG_DWORD;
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
