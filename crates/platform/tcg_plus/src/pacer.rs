/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.857952
+ Revised: 	2026/12/21 13:49:40.857952
*/

//! The gate every TCG+ call waits in: one call at a time, a pause after each, and once TCG+ has blocked a call every
//! later call fails at once until the block is cleared.

use std::{
    future::Future,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use futures_util::lock::Mutex;

use crate::{error::TcgPlusError, time::pause};

/// The gate, shared by every copy of one client.
pub(crate) struct Pacer {
    turn: Mutex<()>,
    pause: Duration,
    blocked: AtomicBool,
}

impl Pacer {
    pub(crate) fn new(pause: Duration) -> Self {
        Self {
            turn: Mutex::new(()),
            pause,
            blocked: AtomicBool::new(false),
        }
    }

    /// Lets calls through again after a block.
    pub(crate) fn clear_block(&self) {
        self.blocked.store(false, Ordering::SeqCst);
    }

    /// Runs `call` in its turn: after the calls before it, and then the pause. A `call` answering
    /// [`TcgPlusError::Blocked`] blocks every later call.
    pub(crate) async fn turn<T, F>(&self, call: F) -> Result<T, TcgPlusError>
    where
        F: Future<Output = Result<T, TcgPlusError>>,
    {
        if self.is_blocked() {
            return Err(TcgPlusError::Blocked);
        }
        let _turn = self.turn.lock().await;
        if self.is_blocked() {
            return Err(TcgPlusError::Blocked);
        }
        let answer = call.await;
        if matches!(answer, Err(TcgPlusError::Blocked)) {
            self.blocked.store(true, Ordering::SeqCst);
        }
        let paused = if self.pause.is_zero() {
            Ok(())
        } else {
            pause(self.pause).await
        };
        match (answer, paused) {
            (Ok(value), Ok(())) => Ok(value),
            (Err(error), _) | (Ok(_), Err(error)) => Err(error),
        }
    }

    fn is_blocked(&self) -> bool {
        self.blocked.load(Ordering::SeqCst)
    }
}
