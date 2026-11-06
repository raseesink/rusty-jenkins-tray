use crate::login::{Error, LABEL, MAX_ENTRY, Store};
use std::io;
use winreg::{
    RegKey, RegValue,
    enums::{HKEY_CURRENT_USER, REG_SZ},
};
pub(super) struct RegistryStore {
    path: String,
    value: String,
}
impl Default for RegistryStore {
    fn default() -> Self {
        Self {
            path: r"Software\Microsoft\Windows\CurrentVersion\Run".into(),
            value: LABEL.into(),
        }
    }
}
impl Store for RegistryStore {
    fn read(&self) -> Result<Option<String>, Error> {
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let key = match root.open_subkey(&self.path) {
            Ok(key) => key,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        match key.get_raw_value(&self.value) {
            Ok(value) => decode(value).map(Some),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    fn write(&self, value: Option<&str>) -> Result<(), Error> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(&self.path)?;
        match value {
            Some(value) => key.set_value(&self.value, &value),
            None => key.delete_value(&self.value),
        }
        .map_err(Into::into)
    }
}
fn decode(value: RegValue) -> Result<String, Error> {
    if value.vtype != REG_SZ
        || value.bytes.len() as u64 > MAX_ENTRY
        || value.bytes.len() < 2
        || !value.bytes.len().is_multiple_of(2)
    {
        return Err(Error::Storage);
    }
    let mut units: Vec<_> = value
        .bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();
    if units.pop() != Some(0) || units.contains(&0) {
        return Err(Error::Storage);
    }
    String::from_utf16(&units).map_err(|_| Error::Storage)
}
#[cfg(test)]
#[path = "../../../tests/support/login_windows.rs"]
mod tests;
