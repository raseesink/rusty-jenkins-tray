use super::{Configuration, PollControl, PollReport, Poller, SnapshotSource, next_refresh_delay};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
    time::Instant,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkerError {
    Closed,
    Panicked,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkerUpdate {
    pub request_id: u64,
    pub checked_at: time::UtcDateTime,
    pub report: PollReport,
}
struct Request {
    id: u64,
    configuration: Option<Configuration>,
}

pub struct Worker {
    control: Arc<PollControl>,
    commands: Sender<Request>,
    thread: Option<JoinHandle<()>>,
    next_id: AtomicU64,
}
impl Worker {
    pub fn spawn(
        configuration: Configuration,
        source: Box<dyn SnapshotSource>,
    ) -> (Self, Receiver<WorkerUpdate>) {
        Self::spawn_with_wake(configuration, source, || {})
    }

    pub(crate) fn spawn_with_wake(
        mut configuration: Configuration,
        mut source: Box<dyn SnapshotSource>,
        wake: impl Fn() + Send + 'static,
    ) -> (Self, Receiver<WorkerUpdate>) {
        let (commands, requests) = mpsc::channel::<Request>();
        let (publish, updates) = mpsc::channel();
        let control = Arc::new(PollControl::default());
        let worker_control = control.clone();
        let handle = thread::spawn(move || {
            let epoch = Instant::now();
            let now = || epoch.elapsed();
            let mut poller = Poller::default();
            let mut request_id = 0;
            while !worker_control.stop.load(Ordering::Acquire) {
                for request in requests.try_iter() {
                    apply(request, &mut configuration, &mut request_id);
                }
                worker_control.cancel.store(false, Ordering::Release);
                let report = poller.refresh(&configuration, source.as_mut(), &worker_control, &now);
                let completed = report.completed_at;
                if worker_control.stop.load(Ordering::Acquire) {
                    break;
                }
                if publish
                    .send(WorkerUpdate {
                        request_id,
                        checked_at: time::UtcDateTime::now(),
                        report,
                    })
                    .is_err()
                {
                    break;
                }
                wake();
                if let Ok(request) = requests.recv_timeout(next_refresh_delay(
                    completed,
                    now(),
                    std::time::Duration::from_secs(configuration.refresh_interval_seconds()),
                )) {
                    apply(request, &mut configuration, &mut request_id);
                }
            }
        });
        (
            Self {
                control,
                commands,
                thread: Some(handle),
                next_id: AtomicU64::new(1),
            },
            updates,
        )
    }
    /// IDs are opaque selection revisions. Consumers should accept only the ID
    /// returned by their latest refresh; automatic repeats retain that ID.
    pub fn refresh(&self, configuration: Configuration) -> Result<u64, WorkerError> {
        if self.control.stop.load(Ordering::Acquire) {
            return Err(WorkerError::Closed);
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.commands
            .send(Request {
                id,
                configuration: Some(configuration),
            })
            .map_err(|_| WorkerError::Closed)?;
        Ok(id)
    }
    pub fn cancel(&self) {
        self.control.cancel();
    }
    /// Nonblocking stop. Join with shutdown once any in-flight operation returns.
    pub fn request_stop(&self) {
        self.control.stop();
        let _ = self.commands.send(Request {
            id: 0,
            configuration: None,
        });
    }
    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
    pub fn shutdown(&mut self) -> Result<(), WorkerError> {
        self.request_stop();
        match self.thread.take() {
            Some(handle) => handle.join().map_err(|_| WorkerError::Panicked),
            None => Ok(()),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
fn apply(request: Request, configuration: &mut Configuration, id: &mut u64) {
    if let Some(next) = request.configuration {
        *configuration = next;
        *id = request.id;
    }
}
