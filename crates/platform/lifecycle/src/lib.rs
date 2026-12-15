/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:52:13.654366
+ Revised: 	2026/12/15 13:51:15.633968
*/

//! Stopping cleanly. Work that runs beside the UI (an update's download and install, today) registers here with the
//! flag it watches to stop; quitting ([`Lifecycle::shutdown`]) raises every flag and waits, up to a limit, for the
//! work to end, so a file being written is finished or removed rather than cut off. Work registered after the
//! shutdown began is told to stop at once.
//!
//! The UI thread's own writes (the database, the settings) need nothing: they finish before the window's close is
//! even handled, and each is atomic.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

/// The work running now, and whether quitting has begun.
#[derive(Default)]
struct State {
    stopping: bool,
    next_id: u64,
    running: Vec<(u64, &'static str, Arc<AtomicBool>)>,
}

/// Background work and the quitting of it.
#[derive(Default)]
pub struct Lifecycle {
    state: Mutex<State>,
    ended: Condvar,
}

impl Lifecycle {
    /// A new, empty one (the app uses [`global`]; tests make their own).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // a panic in one piece of work mustn't stop the app from quitting
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Registers work called `name` that stops when `cancel` is raised; it counts as running until the returned
    /// [`Task`] is dropped, which the work does when it ends.
    #[must_use = "the work counts as running only while the task lives"]
    pub fn register(&self, name: &'static str, cancel: Arc<AtomicBool>) -> Task<'_> {
        let mut state = self.state();
        if state.stopping {
            cancel.store(true, Ordering::SeqCst);
        }
        let id = state.next_id;
        state.next_id += 1;
        state.running.push((id, name, cancel));
        Task { owner: self, id }
    }

    /// Tells every piece of work to stop and waits up to `limit` for all of it to end; the names of the work still
    /// running then, in the order it started (empty when everything stopped).
    pub fn shutdown(&self, limit: Duration) -> Vec<&'static str> {
        let mut state = self.state();
        state.stopping = true;
        for (_, _, cancel) in &state.running {
            cancel.store(true, Ordering::SeqCst);
        }
        let (state, _) = self
            .ended
            .wait_timeout_while(state, limit, |s| !s.running.is_empty())
            .unwrap_or_else(PoisonError::into_inner);
        state.running.iter().map(|(_, name, _)| *name).collect()
    }

    /// Clears the mark a shutdown left, so work registered from now on runs as usual: a restart that didn't happen
    /// keeps the app running. Work already told to stop stays stopped; the caller starts it again.
    pub fn resume(&self) {
        self.state().stopping = false;
    }

    fn end(&self, id: u64) {
        self.state().running.retain(|(running, _, _)| *running != id);
        self.ended.notify_all();
    }
}

/// A piece of registered work; dropping it says the work ended.
pub struct Task<'a> {
    owner: &'a Lifecycle,
    id: u64,
}

impl Drop for Task<'_> {
    fn drop(&mut self) {
        self.owner.end(self.id);
    }
}

/// The app's one lifecycle.
pub fn global() -> &'static Lifecycle {
    static GLOBAL: OnceLock<Lifecycle> = OnceLock::new();
    GLOBAL.get_or_init(Lifecycle::new)
}
