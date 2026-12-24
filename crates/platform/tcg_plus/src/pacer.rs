/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:40.857952
+ Revised: 	2026/12/25 00:04:28.472233
*/

//! The gate every TCG+ call waits in: one call at a time, a pause after each, and once TCG+ has blocked a call every
//! later call fails at once for [`COOL_DOWN`], or until the block is cleared: "wait a while and try again" then works
//! from any screen, and nothing hammers a firewall that said no.

use std::{
    future::Future,
    sync::{Mutex as Lock, PoisonError},
    time::Duration,
};

use futures_util::lock::Mutex;

use crate::{
    error::TcgPlusError,
    time::{Mark, mark, millis_since, pause},
};

/// How long a block keeps every call back.
const COOL_DOWN: Duration = Duration::from_mins(2);

/// The gate, shared by every copy of one client.
pub(crate) struct Pacer {
    turn: Mutex<()>,
    pause: Duration,
    cool_down: Duration,
    /// When TCG+ last blocked a call, until the block is over.
    blocked: Lock<Option<Mark>>,
}

impl Pacer {
    pub(crate) fn new(pause: Duration) -> Self {
        Self {
            turn: Mutex::new(()),
            pause,
            cool_down: COOL_DOWN,
            blocked: Lock::new(None),
        }
    }

    /// Lets calls through again after a block, without waiting for it to be over.
    pub(crate) fn clear_block(&self) {
        self.set_blocked(None);
    }

    /// Runs `call` in its turn: after the calls before it, and then the pause. A `call` answering
    /// [`TcgPlusError::Blocked`] keeps every later call back until the block is over.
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
            self.set_blocked(Some(mark()));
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
        let since = *self.blocked.lock().unwrap_or_else(PoisonError::into_inner);
        since.is_some_and(|since| millis_since(since) < self.cool_down.as_secs_f64() * 1000.0)
    }

    fn set_blocked(&self, since: Option<Mark>) {
        *self.blocked.lock().unwrap_or_else(PoisonError::into_inner) = since;
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::time::Duration;

    use super::Pacer;
    use crate::error::TcgPlusError;

    /// Regression: only resuming an import or signing in again ended a block, so **Try again** never reached TCG+.
    #[tokio::test(flavor = "current_thread")]
    async fn a_block_is_over_after_its_cool_down() {
        let pacer = Pacer {
            cool_down: Duration::from_millis(200),
            ..Pacer::new(Duration::ZERO)
        };
        let blocked: Result<(), _> = pacer.turn(async { Err(TcgPlusError::Blocked) }).await;
        assert_eq!(blocked, Err(TcgPlusError::Blocked));
        assert_eq!(pacer.turn(async { Ok(1) }).await, Err(TcgPlusError::Blocked));
        std::thread::sleep(Duration::from_millis(250));
        assert_eq!(pacer.turn(async { Ok(1) }).await, Ok(1));
    }
}
