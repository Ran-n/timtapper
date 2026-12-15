/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:42.690415
+ Revised: 	2026/12/15 15:46:42.690415
*/

//! The wake-up a sleeping piece of work waits on, so quitting ends its sleep at once.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// A wake-up a waiting thread sleeps on. [`Wakeup::wake`] ends one wait; a wake given while nothing waits is kept for
/// the next wait, so a wake is never lost between a flag being raised and the wait starting.
#[derive(Default)]
pub struct Wakeup {
    woken: Mutex<bool>,
    rang: Condvar,
}

impl Wakeup {
    /// A new one, shared by the waiter and whoever wakes it.
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn woken(&self) -> MutexGuard<'_, bool> {
        self.woken.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ends the current wait, or the next one.
    pub fn wake(&self) {
        *self.woken() = true;
        self.rang.notify_all();
    }

    /// Sleeps until woken, without a limit. Always true when it returns: it only returns once woken.
    pub fn wait(&self) -> bool {
        let guard = self.woken();
        let mut guard = self
            .rang
            .wait_while(guard, |woken| !*woken)
            .unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut *guard)
    }

    /// Sleeps until woken or `limit` passes; whether it was woken. A wake is used up by the wait it ends.
    pub fn wait_for(&self, limit: Duration) -> bool {
        let guard = self.woken();
        let (mut guard, _) = self
            .rang
            .wait_timeout_while(guard, limit, |woken| !*woken)
            .unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut *guard)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Wakeup;

    #[test]
    fn a_wake_given_before_the_wait_is_kept_for_it() {
        let wake = Wakeup::new();
        wake.wake();
        assert!(wake.wait(), "the wait returns at once");
        assert!(!wake.wait_for(Duration::ZERO), "a wake is used up by the wait it ends");
    }

    #[test]
    fn a_wait_with_no_wake_runs_out() {
        assert!(!Wakeup::new().wait_for(Duration::ZERO));
    }
}
