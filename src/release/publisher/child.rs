use super::{Gate, PublisherError};
use std::{
    ffi::OsString,
    io::{self, Write},
    time::Duration,
};
use subprocess::{Communicator, Exec, Job, Redirection};

const MAX_OUTPUT: usize = 4096;
const SLICE: Duration = Duration::from_millis(10);
#[derive(Clone)]
pub(super) struct CommandSpec {
    pub program: OsString,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
}
#[derive(Default)]
struct Capture {
    bytes: Vec<u8>,
    overflow: bool,
}
impl Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_OUTPUT - self.bytes.len() {
            self.overflow = true;
            return Err(io::Error::other("native output limit"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
trait Running {
    fn read(&mut self, stdout: &mut dyn Write, stderr: &mut dyn Write) -> io::Result<()>;
    fn status(&self) -> io::Result<Option<bool>>;
}
struct KillGuard(Job);
impl Drop for KillGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
struct NativeChild {
    // Close communication handles before dropping the process owner, including on unwind.
    communication: Communicator,
    guard: KillGuard,
}
impl Running for NativeChild {
    fn read(&mut self, stdout: &mut dyn Write, stderr: &mut dyn Write) -> io::Result<()> {
        self.communication.read_to(stdout, stderr)
    }
    fn status(&self) -> io::Result<Option<bool>> {
        self.guard
            .0
            .wait_timeout(Duration::ZERO)
            .map(|status| status.map(|s| s.success()))
    }
}
fn spawn(spec: &CommandSpec) -> Result<NativeChild, PublisherError> {
    let command = Exec::cmd(spec.program.clone())
        .args(spec.args.clone())
        .env_extend(spec.env.clone())
        .stdin(Redirection::Null)
        .stdout(Redirection::Pipe)
        .stderr(Redirection::Pipe);
    #[cfg(windows)]
    let command = {
        use subprocess::windows::{CREATE_NO_WINDOW, ExecExt};
        command.creation_flags(CREATE_NO_WINDOW)
    };
    let job = command.start().map_err(|_| PublisherError::Unavailable)?;
    attach(job, &mut Job::communicate)
}
type Communicate<'a> = dyn FnMut(&mut Job) -> io::Result<Communicator> + 'a;
fn attach(job: Job, communicate: &mut Communicate<'_>) -> Result<NativeChild, PublisherError> {
    let mut guard = KillGuard(job);
    let communication = communicate(&mut guard.0)
        .map_err(|_| PublisherError::Io)?
        .limit_time(SLICE)
        .limit_size(MAX_OUTPUT + 1);
    Ok(NativeChild {
        communication,
        guard,
    })
}
pub(super) fn run_command(
    spec: &CommandSpec,
    gate: &mut Gate<'_>,
) -> Result<Vec<u8>, PublisherError> {
    run_with(spec, gate, &mut |spec| Ok(Box::new(spawn(spec)?)))
}
type Spawn<'a> = dyn FnMut(&CommandSpec) -> Result<Box<dyn Running>, PublisherError> + 'a;
fn run_with(
    spec: &CommandSpec,
    gate: &mut Gate<'_>,
    spawn: &mut Spawn<'_>,
) -> Result<Vec<u8>, PublisherError> {
    gate.check()?;
    let mut child = spawn(spec)?;
    let mut out = Capture::default();
    let mut err = Capture::default();
    loop {
        gate.check()?;
        let before = out.bytes.len() + err.bytes.len();
        let result = child.read(&mut out, &mut err);
        if out.overflow || err.overflow {
            return Err(PublisherError::Output);
        }
        let complete = match result {
            Ok(()) => true,
            Err(e) if e.kind() == io::ErrorKind::TimedOut => false,
            Err(_) => return Err(PublisherError::Io),
        };
        let after = out.bytes.len() + err.bytes.len();
        match child.status().map_err(|_| PublisherError::Io)? {
            Some(false) => return Err(PublisherError::Untrusted),
            Some(true) if complete && before == after => {
                gate.check()?;
                return Ok(out.bytes);
            }
            _ => {}
        }
        // EOF can precede process exit. Avoid spinning while retaining the same total budget.
        if complete && before == after {
            std::thread::sleep(SLICE);
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/support/publisher_child.rs"]
mod tests;
