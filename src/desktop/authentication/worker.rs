use crate::{
    credentials::{CredentialError, CredentialVault, Credentials},
    polling::WorkerError,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

pub trait CredentialBackend<T = Credentials>: Send {
    fn presence(&mut self, controller: &str) -> Result<bool, CredentialError>;
    fn save(&mut self, controller: &str, credentials: &T) -> Result<(), CredentialError>;
    fn forget(&mut self, controller: &str) -> Result<(), CredentialError>;
}
impl CredentialBackend for CredentialVault {
    fn presence(&mut self, controller: &str) -> Result<bool, CredentialError> {
        self.load(controller).map(|pair| pair.is_some())
    }
    fn save(&mut self, controller: &str, credentials: &Credentials) -> Result<(), CredentialError> {
        CredentialVault::save(self, controller, credentials)
    }
    fn forget(&mut self, controller: &str) -> Result<(), CredentialError> {
        self.delete(controller)
    }
}
pub type CredentialCommand = Command<Credentials>;
pub type CredentialWorker = CommandWorker<Credentials>;
#[derive(Debug)]
pub enum Command<T> {
    Inspect,
    Save(T),
    Forget,
}
pub struct CredentialUpdate {
    pub id: u64,
    pub controller: String,
    pub mutation: bool,
    pub result: Result<bool, CredentialError>,
}
struct Request<T> {
    id: u64,
    controller: String,
    command: Command<T>,
}
#[derive(Default)]
struct Control {
    latest: AtomicU64,
    stop: AtomicBool,
}
pub struct CommandWorker<T: Send + 'static> {
    commands: Sender<Option<Request<T>>>,
    control: Arc<Control>,
    thread: Option<JoinHandle<()>>,
}
impl<T: Send + 'static> CommandWorker<T> {
    pub fn spawn(backend: Box<dyn CredentialBackend<T>>) -> (Self, Receiver<CredentialUpdate>) {
        let (commands, requests) = mpsc::channel();
        let (publish, updates) = mpsc::channel();
        let control = Arc::new(Control::default());
        let thread_control = control.clone();
        let handle = thread::spawn(move || work(backend, requests, publish, thread_control));
        (
            Self {
                commands,
                control,
                thread: Some(handle),
            },
            updates,
        )
    }
    pub fn request(&mut self, controller: &str, command: Command<T>) -> Result<u64, WorkerError> {
        if self.control.stop.load(Ordering::Acquire) {
            return Err(WorkerError::Closed);
        }
        let id = self.control.latest.fetch_add(1, Ordering::AcqRel) + 1;
        self.commands
            .send(Some(Request {
                id,
                controller: controller.into(),
                command,
            }))
            .map_err(|_| WorkerError::Closed)?;
        Ok(id)
    }
    pub fn invalidate_reads(&mut self) {
        self.control.latest.fetch_add(1, Ordering::AcqRel);
    }
    pub fn stop(&mut self) {
        self.control.stop.store(true, Ordering::Release);
        let _ = self.commands.send(None);
    }
    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
    pub fn join(&mut self) -> Result<(), WorkerError> {
        self.stop();
        match self.thread.take() {
            Some(handle) => handle.join().map_err(|_| WorkerError::Panicked),
            None => Ok(()),
        }
    }
}
impl<T: Send + 'static> Drop for CommandWorker<T> {
    fn drop(&mut self) {
        let _ = self.join();
    }
}
fn work<T: Send + 'static>(
    mut backend: Box<dyn CredentialBackend<T>>,
    requests: Receiver<Option<Request<T>>>,
    publish: Sender<CredentialUpdate>,
    control: Arc<Control>,
) {
    while let Ok(Some(request)) = requests.recv() {
        let mutation = !matches!(request.command, Command::Inspect);
        if !mutation
            && (control.stop.load(Ordering::Acquire)
                || control.latest.load(Ordering::Acquire) != request.id)
        {
            continue;
        }
        let result = match request.command {
            Command::Inspect => backend.presence(&request.controller),
            Command::Save(credentials) => backend
                .save(&request.controller, &credentials)
                .map(|()| true),
            Command::Forget => backend.forget(&request.controller).map(|()| false),
        };
        // Accepted mutations finish even after the UI receiver closes.
        let _ = publish.send(CredentialUpdate {
            id: request.id,
            controller: request.controller,
            mutation,
            result,
        });
    }
}

#[cfg(test)]
#[path = "../../../tests/support/credential_worker.rs"]
mod tests;
