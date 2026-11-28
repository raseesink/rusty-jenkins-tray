use super::{ActivationHandle, AlertBackend, AlertError, AlertMessage, Permission, SoundError};
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread::{self, JoinHandle},
};
pub const QUEUE_CAPACITY: usize = 32;
enum Command {
    Check(bool),
    Preview(PathBuf),
    Play(PathBuf),
    Deliver(AlertMessage),
}
struct Request {
    epoch: u64,
    command: Command,
}
struct Update {
    epoch: Option<u64>,
    permission: Option<Permission>,
    error: Option<AlertError>,
    management: bool,
    playback: Option<Playback>,
}
enum Playback {
    Preview(Result<(), SoundError>),
    Automatic(Result<(), SoundError>),
}
#[derive(Default)]
struct Mailbox {
    updates: VecDeque<Update>,
    overflow: bool,
}
impl Mailbox {
    fn push(&mut self, update: Update) {
        if self.updates.len() == QUEUE_CAPACITY {
            // At most one management command is outstanding; keep its result.
            let index = self
                .updates
                .iter()
                .position(|u| !u.management)
                .expect("bounded results contain delivery updates");
            self.updates.remove(index);
            self.overflow = true;
        }
        self.updates.push_back(update);
    }
}
#[derive(Default)]
struct Control {
    epoch: AtomicU64,
    stop: AtomicBool,
    results: Mutex<Mailbox>,
}
pub struct AlertService {
    activation: ActivationHandle,
    commands: SyncSender<Option<Request>>,
    control: Arc<Control>,
    thread: Option<JoinHandle<Result<(), AlertError>>>,
    pub permission: Permission,
    pub error: Option<AlertError>,
    pub preview_result: Option<Result<(), SoundError>>,
    management_pending: bool,
}
impl AlertService {
    pub fn spawn(mut backend: Box<dyn AlertBackend>) -> Self {
        let activation = ActivationHandle::default();
        backend.bind_activation(activation.clone());
        let (commands, requests) = mpsc::sync_channel(QUEUE_CAPACITY);
        let control = Arc::new(Control::default());
        let worker_control = control.clone();
        let handle = thread::spawn(move || work(backend, requests, worker_control));
        Self {
            activation,
            commands,
            control,
            thread: Some(handle),
            permission: Permission::Unknown,
            error: None,
            preview_result: None,
            management_pending: false,
        }
    }
    pub fn management_pending(&self) -> bool {
        self.management_pending
    }
    pub fn take_activation(&mut self) -> bool {
        if self.is_finished() {
            self.activation.close();
        }
        self.activation.take()
    }
    pub fn check(&mut self) -> Result<(), AlertError> {
        self.manage(false)
    }
    pub fn allow(&mut self) -> Result<(), AlertError> {
        self.manage(true)
    }
    fn manage(&mut self, request: bool) -> Result<(), AlertError> {
        self.queue_management(Command::Check(request))
    }
    pub fn preview(&mut self, path: PathBuf) -> Result<(), AlertError> {
        self.queue_management(Command::Preview(path))?;
        self.preview_result = None;
        Ok(())
    }
    fn queue_management(&mut self, command: Command) -> Result<(), AlertError> {
        if self.management_pending {
            return Err(AlertError::Busy);
        }
        self.queue(command)?;
        self.management_pending = true;
        Ok(())
    }
    pub fn submit_sound(&mut self, path: PathBuf) -> Result<(), AlertError> {
        self.queue(Command::Play(path))
    }
    pub fn submit(&mut self, message: AlertMessage) -> Result<(), AlertError> {
        self.queue(Command::Deliver(message))
    }
    fn queue(&mut self, command: Command) -> Result<(), AlertError> {
        let result = if self.control.stop.load(Ordering::Acquire) {
            Err(AlertError::Closed)
        } else {
            self.commands
                .try_send(Some(Request {
                    epoch: self.control.epoch.load(Ordering::Acquire),
                    command,
                }))
                .map_err(queue_error)
        };
        if let Err(error) = result {
            self.error = Some(error);
        }
        result
    }
    pub fn invalidate(&mut self) {
        self.control.epoch.fetch_add(1, Ordering::AcqRel);
    }
    pub fn poll(&mut self) {
        let mailbox =
            std::mem::take(&mut *self.control.results.lock().expect("alert result mailbox"));
        for update in mailbox.updates {
            if update
                .epoch
                .is_some_and(|epoch| epoch != self.control.epoch.load(Ordering::Acquire))
            {
                continue;
            }
            if update.management {
                self.management_pending = false;
            }
            if let Some(playback) = update.playback {
                match playback {
                    Playback::Preview(result) => self.preview_result = Some(result),
                    Playback::Automatic(Err(error)) => {
                        self.error = Some(AlertError::CustomSound(error))
                    }
                    Playback::Automatic(Ok(())) => {}
                }
                continue;
            }
            self.permission = update.permission.unwrap_or(Permission::Unknown);
            // An unrelated successful send must not hide a skipped/failed alert.
            if update.management || update.error.is_some() {
                self.error = update.error;
            }
        }
        if mailbox.overflow {
            self.error = Some(AlertError::QueueFull);
        }
        if self.is_finished() && !self.control.stop.load(Ordering::Acquire) {
            self.activation.close();
            self.management_pending = false;
            self.error = Some(AlertError::Worker);
        }
    }
    pub fn stop(&mut self) {
        self.activation.close();
        self.control.stop.store(true, Ordering::Release);
        let _ = self.commands.try_send(None);
    }
    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
    pub fn join(&mut self) -> Result<(), AlertError> {
        self.stop();
        match self.thread.take() {
            Some(handle) => handle
                .join()
                .map_err(|_| AlertError::Worker)
                .and_then(|result| result),
            None => Ok(()),
        }
    }
}
impl Drop for AlertService {
    fn drop(&mut self) {
        let _ = self.join();
    }
}
fn queue_error(error: TrySendError<Option<Request>>) -> AlertError {
    match error {
        TrySendError::Full(_) => AlertError::QueueFull,
        TrySendError::Disconnected(_) => AlertError::Closed,
    }
}
fn work(
    mut backend: Box<dyn AlertBackend>,
    requests: Receiver<Option<Request>>,
    control: Arc<Control>,
) -> Result<(), AlertError> {
    while let Ok(Some(request)) = requests.recv() {
        if control.stop.load(Ordering::Acquire) {
            break;
        }
        let (management, epoch) = match &request.command {
            Command::Check(_) | Command::Preview(_) => (true, None),
            Command::Deliver(_) | Command::Play(_) => (false, Some(request.epoch)),
        };
        let cancelled = || {
            control.stop.load(Ordering::Acquire)
                || epoch.is_some_and(|epoch| epoch != control.epoch.load(Ordering::Acquire))
        };
        if cancelled() {
            continue;
        }
        let (permission, error, playback) = match request.command {
            Command::Check(request) => {
                let result = backend.permission(request);
                (result.ok(), result.err(), None)
            }
            Command::Preview(path) => (
                None,
                None,
                Some(Playback::Preview(backend.play_sound(&path))),
            ),
            Command::Play(path) => (
                None,
                None,
                Some(Playback::Automatic(backend.play_sound(&path))),
            ),
            Command::Deliver(message) => {
                let authorization = backend.permission(false);
                if cancelled() {
                    continue;
                }
                let result = match authorization {
                    Ok(Permission::Granted) => backend.send(&message),
                    Ok(_) => Err(AlertError::Permission),
                    Err(error) => Err(error),
                };
                (authorization.ok(), result.err(), None)
            }
        };
        control
            .results
            .lock()
            .expect("alert result mailbox")
            .push(Update {
                epoch,
                permission,
                error,
                management,
                playback,
            });
    }
    backend.shutdown()
}

#[cfg(test)]
#[path = "../../tests/support/alert_worker.rs"]
mod tests;
