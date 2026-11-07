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
        self.read_with(&mut NativeRegistry)
    }
    fn write(&self, value: Option<&str>) -> Result<(), Error> {
        self.write_with(value, &mut NativeRegistry)
    }
}
trait RegistryOperations {
    type Key;
    fn open(&mut self, path: &str) -> io::Result<Self::Key>;
    fn create(&mut self, path: &str) -> io::Result<Self::Key>;
    fn get(&mut self, key: &Self::Key, value: &str) -> io::Result<RegValue<'static>>;
    fn set(&mut self, key: &Self::Key, name: &str, value: &str) -> io::Result<()>;
    fn delete(&mut self, key: &Self::Key, name: &str) -> io::Result<()>;
}
struct NativeRegistry;
impl RegistryOperations for NativeRegistry {
    type Key = RegKey;
    fn open(&mut self, path: &str) -> io::Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER).open_subkey(path)
    }
    fn create(&mut self, path: &str) -> io::Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(path)
            .map(|(key, _)| key)
    }
    fn get(&mut self, key: &RegKey, name: &str) -> io::Result<RegValue<'static>> {
        key.get_raw_value(name)
    }
    fn set(&mut self, key: &RegKey, name: &str, value: &str) -> io::Result<()> {
        key.set_value(name, &value)
    }
    fn delete(&mut self, key: &RegKey, name: &str) -> io::Result<()> {
        key.delete_value(name)
    }
}
impl RegistryStore {
    fn read_with(&self, operations: &mut impl RegistryOperations) -> Result<Option<String>, Error> {
        let key = match operations.open(&self.path) {
            Ok(key) => key,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        match operations.get(&key, &self.value) {
            Ok(value) => decode(value).map(Some),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    fn write_with(
        &self,
        value: Option<&str>,
        operations: &mut impl RegistryOperations,
    ) -> Result<(), Error> {
        let key = operations.create(&self.path)?;
        match value {
            Some(value) => operations.set(&key, &self.value, value),
            None => operations.delete(&key, &self.value),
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
