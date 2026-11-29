//! Fixed lifecycle evidence. Call only while holding settings instance ownership.
use atomicwrites::{AllowOverwrite, AtomicFile};
use std::{
    collections::VecDeque,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc::{self, Sender},
    thread,
};

const WORKER_FAILED: &str = "worker failed";
const TRAY_FAILED: &str = "tray failed";
const TOKENS: [&str; 8] = [
    "startup",
    "ready",
    "completed",
    "failed",
    "previous session incomplete",
    "history reset",
    WORKER_FAILED,
    TRAY_FAILED,
];

pub enum Lifecycle {
    Ready,
    Completed,
    Failed,
}

pub(crate) enum RuntimeFailure {
    Worker,
    Tray,
}

enum RuntimeMessage {
    Failure(RuntimeFailure),
    Finish,
}

#[derive(Default)]
pub(crate) struct RuntimeRecorder(Option<Sender<RuntimeMessage>>);

impl RuntimeRecorder {
    pub(crate) fn record(&self, failure: RuntimeFailure) {
        if let Some(sender) = &self.0 {
            let _ = sender.send(RuntimeMessage::Failure(failure));
        }
    }
}

struct FinishRuntime(Sender<RuntimeMessage>);

impl Drop for FinishRuntime {
    fn drop(&mut self) {
        let _ = self.0.send(RuntimeMessage::Finish);
    }
}

pub(crate) fn with_runtime_journal<T>(
    journal: Option<&mut StartupJournal>,
    run: impl FnOnce(RuntimeRecorder) -> T,
) -> T {
    let Some(journal) = journal else {
        return run(RuntimeRecorder::default());
    };
    thread::scope(|scope| {
        let (sender, receiver) = mpsc::channel();
        let writer = thread::Builder::new()
            .name("desktop-diagnostics".into())
            .spawn_scoped(scope, move || {
                while let Ok(RuntimeMessage::Failure(failure)) = receiver.recv() {
                    journal.push(match failure {
                        RuntimeFailure::Worker => WORKER_FAILED,
                        RuntimeFailure::Tray => TRAY_FAILED,
                    });
                    nonfatal(journal.persist());
                }
            });
        let recorder = RuntimeRecorder(nonfatal(writer).map(|_| sender.clone()));
        let _finish = FinishRuntime(sender);
        run(recorder)
    })
}

pub struct StartupJournal {
    path: PathBuf,
    entries: VecDeque<&'static str>,
}

impl StartupJournal {
    pub fn start(settings: &Path) -> io::Result<Self> {
        Self::start_with(settings, &mut |path| {
            File::open(path).map(|file| Box::new(file) as Box<dyn Read>)
        })
    }

    /// Start with a supplied history reader, retaining the same validation and bounds.
    /// Callers must hold exclusive settings ownership, as with `start`.
    pub fn start_with(
        settings: &Path,
        open: &mut dyn FnMut(&Path) -> io::Result<Box<dyn Read>>,
    ) -> io::Result<Self> {
        let mut name = settings
            .file_name()
            .ok_or_else(|| io::Error::other("invalid settings filename"))?
            .to_os_string();
        name.push(".startup-journal");
        let path = settings.with_file_name(name);
        let entries = if regular_or_missing(&path)? {
            let mut bytes = Vec::new();
            let read = open(&path).and_then(|reader| reader.take(4097).read_to_end(&mut bytes));
            match read {
                Ok(_) => {}
                Err(error) => return Err(error),
            }
            parse(&bytes).unwrap_or_else(|| VecDeque::from(["history reset"]))
        } else {
            VecDeque::new()
        };
        let mut journal = Self { path, entries };
        if matches!(
            journal.entries.back().copied(),
            Some("startup" | "ready" | WORKER_FAILED | TRAY_FAILED)
        ) {
            journal.push("previous session incomplete");
        }
        journal.push("startup");
        journal.persist()?;
        Ok(journal)
    }

    pub fn record(&mut self, event: Lifecycle) -> io::Result<()> {
        self.push(match event {
            Lifecycle::Ready => "ready",
            Lifecycle::Completed => "completed",
            Lifecycle::Failed => "failed",
        });
        self.persist()
    }

    fn push(&mut self, token: &'static str) {
        if self.entries.len() == 64 {
            self.entries.pop_front();
        }
        self.entries.push_back(token);
    }

    fn persist(&self) -> io::Result<()> {
        regular_or_missing(&self.path)?;
        let content = self
            .entries
            .iter()
            .map(|token| format!("{token}\n"))
            .collect::<String>();
        AtomicFile::new(&self.path, AllowOverwrite)
            .write(|file| file.write_all(content.as_bytes()))
            .map_err(io::Error::other)
    }
}

fn regular_or_missing(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(true),
        Ok(_) => Err(io::Error::other("nonregular journal")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn parse(bytes: &[u8]) -> Option<VecDeque<&'static str>> {
    if bytes.len() > 4096 {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    if !text.is_empty() && !text.ends_with('\n') {
        return None;
    }
    let mut entries = VecDeque::new();
    for line in text.split_terminator('\n') {
        let token = TOKENS.iter().find(|token| **token == line)?;
        entries.push_back(*token);
        if entries.len() > 64 {
            return None;
        }
    }
    Some(entries)
}

pub(crate) fn nonfatal<T>(result: io::Result<T>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(_) => {
            let _ = writeln!(
                io::stderr(),
                "Startup diagnostics unavailable; monitoring can continue."
            );
            None
        }
    }
}
