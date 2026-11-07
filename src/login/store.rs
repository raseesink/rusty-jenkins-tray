use super::{Error, MAX_ENTRY, Target};
use crate::desktop::instance::InstanceGuard;
use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
    sync::Arc,
};
pub trait Store: Send + Sync {
    fn read(&self) -> Result<Option<String>, Error>;
    fn write(&self, value: Option<&str>) -> Result<(), Error>;
}
pub struct FileStore {
    path: PathBuf,
}
impl FileStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}
impl FileStore {
    fn read_with_ancestors(
        &self,
        metadata: &mut dyn FnMut(&std::path::Path) -> io::Result<fs::Metadata>,
    ) -> Result<Option<String>, Error> {
        match fs::symlink_metadata(&self.path) {
            Ok(meta) if !meta.is_file() || meta.len() > MAX_ENTRY => return Err(Error::Storage),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                // Windows also reports NotFound when a parent component is a file.
                // Only a genuinely missing entry beneath directory ancestors is absent.
                for ancestor in self.path.ancestors().skip(1) {
                    let ancestor = if ancestor.as_os_str().is_empty() {
                        std::path::Path::new(".")
                    } else {
                        ancestor
                    };
                    match metadata(ancestor) {
                        Ok(meta) if meta.is_dir() => return Ok(None),
                        Ok(_) => return Err(Error::Storage),
                        Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                        Err(error) => return Err(error.into()),
                    }
                }
                return Err(Error::Storage);
            }
            Err(e) => return Err(e.into()),
        }
        let mut file = fs::File::open(&self.path)?;
        read_entry(&mut file)
    }
}
impl Store for FileStore {
    fn read(&self) -> Result<Option<String>, Error> {
        self.read_with_ancestors(&mut |path| fs::metadata(path))
    }
    fn write(&self, value: Option<&str>) -> Result<(), Error> {
        if let Some(value) = value {
            fs::create_dir_all(self.path.parent().ok_or(Error::Storage)?)?;
            atomicwrites::AtomicFile::new(
                &self.path,
                atomicwrites::OverwriteBehavior::AllowOverwrite,
            )
            .write(|file| file.write_all(value.as_bytes()))
            .map_err(|_| Error::Storage)
        } else {
            fs::remove_file(&self.path).map_err(Into::into)
        }
    }
}
pub struct Backend {
    pub target: Target,
    store: Arc<dyn Store>,
    gate: PathBuf,
}
impl Backend {
    pub fn new(target: Target, store: Arc<dyn Store>, gate: PathBuf) -> Self {
        Self {
            target,
            store,
            gate,
        }
    }
    pub fn inspect(&self) -> Result<Option<String>, Error> {
        self.store.read()
    }
    pub fn change(&self, expected: Option<String>, enable: bool) -> Result<Option<String>, Error> {
        let payload = self.target.payload();
        if expected
            .as_ref()
            .is_some_and(|s| Target::recognize(self.target.platform(), s).is_none())
            || (!enable && expected.as_deref() != Some(payload.as_str()))
        {
            return Err(Error::Conflict);
        }
        let _guard = InstanceGuard::acquire(&self.gate)
            .map_err(|_| Error::Storage)?
            .ok_or(Error::Busy)?;
        if self.store.read()? != expected {
            return Err(Error::Conflict);
        }
        let next = enable.then_some(payload);
        self.store.write(next.as_deref())?;
        let actual = self.store.read()?;
        if actual != next {
            return Err(Error::Conflict);
        }
        Ok(actual)
    }
}

fn read_entry(reader: &mut dyn Read) -> Result<Option<String>, Error> {
    let mut bytes = Vec::new();
    reader.take(MAX_ENTRY + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_ENTRY {
        return Err(Error::Storage);
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| Error::Storage)
}
#[cfg(test)]
#[path = "../../tests/support/login_store.rs"]
mod tests;
