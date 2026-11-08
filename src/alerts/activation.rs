use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU8, Ordering},
};

const IDLE: u8 = 0;
const PENDING: u8 = 1;
const CLOSED: u8 = 2;

/// Payload-free, coalescing callback endpoint belonging to one alert service.
#[derive(Clone, Default)]
pub struct ActivationHandle(Arc<AtomicU8>);
impl ActivationHandle {
    pub fn request(&self) -> bool {
        self.0
            .try_update(Ordering::AcqRel, Ordering::Acquire, |state| {
                (state != CLOSED).then_some(PENDING)
            })
            .is_ok()
    }
    pub fn ticket(&self) -> ActivationTicket {
        ActivationTicket {
            handle: self.clone(),
            retired: Arc::new(AtomicBool::new(false)),
        }
    }
    pub(crate) fn take(&self) -> bool {
        self.0
            .compare_exchange(PENDING, IDLE, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
    pub(crate) fn close(&self) {
        self.0.store(CLOSED, Ordering::Release);
    }
}

/// A native registration's independently retireable callback authority.
#[derive(Clone)]
pub struct ActivationTicket {
    handle: ActivationHandle,
    retired: Arc<AtomicBool>,
}
impl ActivationTicket {
    pub fn request(&self) -> bool {
        !self.retired.load(Ordering::Acquire) && self.handle.request()
    }
    pub fn retire(&self) {
        self.retired.store(true, Ordering::Release);
    }
}
