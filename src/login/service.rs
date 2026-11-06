use super::{Backend, Error, Target};
use std::{
    sync::Arc,
    thread::{self, JoinHandle},
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Check,
    Enable,
    Disable,
    Replace,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Unknown,
    Missing,
    Current,
    Other,
    Foreign,
}
impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Login launch has not been checked.",
            Self::Missing => "Not configured for login.",
            Self::Current => "Configured for login with this app and settings.",
            Self::Other => "Another app installation or settings file is configured for login.",
            Self::Foreign => "Unrecognized login entry. It will not be changed by this app.",
        }
    }
}
pub struct Service {
    backend: Arc<Backend>,
    pending: Option<JoinHandle<Result<Option<String>, Error>>>,
    snapshot: Option<Option<String>>,
    pub status: Status,
    pub error: Option<Error>,
    stopped: bool,
}
impl Service {
    pub fn new(backend: Backend) -> Self {
        Self {
            backend: Arc::new(backend),
            pending: None,
            snapshot: None,
            status: Status::Unknown,
            error: None,
            stopped: false,
        }
    }
    pub fn target(&self) -> &Target {
        &self.backend.target
    }
    pub fn previous(&self) -> Option<Target> {
        Target::recognize(self.target().platform(), self.snapshot.as_ref()?.as_ref()?)
    }
    pub fn available(&self) -> bool {
        !self.stopped && !self.busy()
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn request(&mut self, command: Command) -> Result<(), Error> {
        if self.stopped {
            return Err(Error::Stopped);
        }
        if self.busy() {
            return Err(Error::Busy);
        }
        let allowed = match command {
            Command::Check => true,
            Command::Enable => self.status == Status::Missing,
            Command::Disable => self.status == Status::Current,
            Command::Replace => self.status == Status::Other,
        };
        if !allowed {
            return Err(Error::Conflict);
        }
        let expected = self.snapshot.clone().flatten();
        let backend = self.backend.clone();
        self.pending = Some(thread::spawn(move || match command {
            Command::Check => backend.inspect(),
            _ => backend.change(expected, command != Command::Disable),
        }));
        self.error = None;
        Ok(())
    }
    pub fn poll(&mut self) {
        if self.pending.as_ref().is_some_and(|h| h.is_finished()) {
            self.finish();
        }
    }
    fn finish(&mut self) {
        let Some(handle) = self.pending.take() else {
            return;
        };
        match handle.join().unwrap_or(Err(Error::Worker)) {
            Ok(value) => {
                self.status = match &value {
                    None => Status::Missing,
                    Some(s) if s == &self.target().payload() => Status::Current,
                    Some(s) if Target::recognize(self.target().platform(), s).is_some() => {
                        Status::Other
                    }
                    Some(_) => Status::Foreign,
                };
                self.snapshot = Some(value);
                self.error = None;
            }
            Err(error) => {
                self.snapshot = None;
                self.status = Status::Unknown;
                self.error = Some(error);
            }
        }
    }
    pub fn stop(&mut self) {
        self.stopped = true;
    }
    pub fn is_finished(&self) -> bool {
        self.pending.as_ref().is_none_or(|h| h.is_finished())
    }
    pub fn join(&mut self) {
        self.stop();
        self.finish();
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.join();
    }
}
