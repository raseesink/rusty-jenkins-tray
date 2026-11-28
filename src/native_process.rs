//! Ownership of one native tool invocation with forced teardown on early return.
use subprocess::Job;

pub(crate) struct KillOnDrop(pub Job);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
