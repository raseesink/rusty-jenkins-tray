use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicU8, Ordering},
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
            retired: Arc::new(Mutex::new(false)),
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
    retired: Arc<Mutex<bool>>,
}
impl ActivationTicket {
    pub fn request(&self) -> bool {
        // Keep the gate through publication so retirement cannot return first.
        self.retired
            .try_lock()
            .is_ok_and(|retired| !*retired && self.handle.request())
    }
    pub fn retire(&self) {
        *self.retired.lock().unwrap_or_else(PoisonError::into_inner) = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn a_callback_does_not_wait_for_the_registration_guard() {
        let handle = ActivationHandle::default();
        let ticket = handle.ticket();
        let guard = ticket.retired.lock().unwrap();
        let callback = ticket.clone();
        let (result, returned) = mpsc::channel();
        let child = std::thread::spawn(move || result.send(callback.request()).unwrap());
        let observed = returned.recv_timeout(Duration::from_secs(2));
        drop(guard);
        child.join().unwrap();

        assert_eq!(observed, Ok(false));
        assert!(!handle.take());
        assert!(ticket.request());
        ticket.retire();
        assert!(handle.take());
        assert!(!ticket.request());
        assert!(!handle.take());
    }

    #[test]
    fn a_poisoned_ticket_fails_closed_without_affecting_other_tickets() {
        let handle = ActivationHandle::default();
        let ticket = handle.ticket();
        assert!(
            std::panic::catch_unwind(|| {
                let _guard = ticket.retired.lock().unwrap();
                panic!("fixture interruption while owning the ticket");
            })
            .is_err()
        );
        assert!(!ticket.request());
        ticket.retire();
        assert!(*ticket.retired.lock().unwrap_err().into_inner());

        let other = handle.ticket();
        assert!(other.request());
        handle.close();
        assert!(!other.request());
        assert!(!handle.take());
    }
}
