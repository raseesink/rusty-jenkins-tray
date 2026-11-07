use super::*;

trait Signals {
    fn create(&mut self, path: &Path) -> io::Result<()>;
    fn metadata(&mut self, path: &Path) -> io::Result<fs::Metadata>;
    fn remove(&mut self, path: &Path) -> io::Result<()>;
}
struct NativeSignals;
impl Signals for NativeSignals {
    fn create(&mut self, path: &Path) -> io::Result<()> {
        File::create_new(path).map(drop)
    }
    fn metadata(&mut self, path: &Path) -> io::Result<fs::Metadata> {
        fs::symlink_metadata(path)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }
}
impl InstanceGuard {
    /// Queue an idempotent reveal for an existing owner, without loading settings.
    pub fn request_open(path: &Path) -> Result<(), InstanceError> {
        let configuration = resolve(path, &mut NativePaths)?;
        if Self::acquire(&configuration)?.is_some() {
            return Err(InstanceError);
        }
        submit(&marker(&configuration), &mut NativeSignals)
    }
    /// Consume pending reveal intent for this exact owned settings target.
    pub fn take_open_request(&self) -> Result<bool, InstanceError> {
        take(&marker(&self.configuration), &mut NativeSignals)
    }
}
fn marker(configuration: &Path) -> PathBuf {
    let mut name = configuration
        .file_name()
        .expect("validated settings target")
        .to_os_string();
    name.push(".instance.open");
    configuration.with_file_name(name)
}
fn valid(metadata: &fs::Metadata) -> bool {
    metadata.is_file() && metadata.len() == 0
}
fn submit(path: &Path, files: &mut impl Signals) -> Result<(), InstanceError> {
    match files.create(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if valid(&files.metadata(path)?) {
                Ok(())
            } else {
                Err(InstanceError)
            }
        }
        Err(error) => Err(error.into()),
    }
}
fn take(path: &Path, files: &mut impl Signals) -> Result<bool, InstanceError> {
    let metadata = match files.metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    if !valid(&metadata) {
        return Err(InstanceError);
    }
    match files.remove(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
#[path = "../../../tests/support/instance_activation.rs"]
mod tests;
