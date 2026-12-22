/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:27.265426
+ Revised: 	2026/12/22 16:56:32.107997
*/

//! The "import all" run over the persisted queue, one event per step: a caller takes its turn between steps (an owner
//! that serves single imports in between). A run stops at the first refusal that won't clear by itself (blocked, signed
//! out, unreachable, or a save that failed) and keeps that event at the head of the queue for a resume; any other
//! failure skips the event and counts it.

use timtapper_clock::now_unix;
use timtapper_tcg_import::ImportReason;

use crate::{
    LOG,
    error::ImportError,
    importer::{Importer, RunState},
    queue::Queue,
    shared::Shared,
    token::TokenVault,
};

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// Starts a run: the cancel from before is cleared, and the batch's counts are shown.
    pub fn begin_run(&mut self) {
        self.cancel.clear();
        self.progress.state = RunState::Running;
        self.recount();
        self.notify();
        self.run_started = now_unix();
    }

    /// Does one step of the run: the next queued event, or the end of the run. `None` while the run goes on; `Some(why
    /// it ended)` on the step that ends it.
    pub async fn run_step<S: Shared>(&mut self, store: &S) -> Option<RunState> {
        if self.cancel.asked() {
            return Some(self.end_run(RunState::Cancelled));
        }
        let Some(&id) = self.ids.first() else {
            return Some(self.end_run(RunState::Finished));
        };
        self.progress.current = Some(id);
        self.notify();
        if let Some(reason) = self.step(store, id).await {
            return Some(self.end_run(RunState::Stopped(reason)));
        }
        if let Err(error) = self.advance() {
            tracing::error!(target: LOG, kind = error.kind(), "the TCG+ queue couldn't be saved");
            return Some(self.end_run(RunState::Stopped(ImportReason::NotKept)));
        }
        self.notify();
        None
    }

    /// Ends the run in `end`: the progress is shown as final, and the end is logged.
    fn end_run(&mut self, end: RunState) -> RunState {
        self.progress.state = end;
        self.progress.current = None;
        self.notify();
        tracing::info!(
            target: LOG,
            done = self.progress.done,
            skipped = self.progress.skipped,
            queued = self.ids.len(),
            state = ?end,
            seconds = now_unix() - self.run_started,
            "TCG+ import run ended"
        );
        end
    }

    /// Runs the queue to its end (in one call): the steps of [`Importer::run_step`] in order.
    pub async fn run<S: Shared>(&mut self, store: &S) {
        self.begin_run();
        loop {
            if self.run_step(store).await.is_some() {
                break;
            }
        }
    }

    /// Clears a block TCG+ put on the calls, then runs the queue on from the event it stopped at.
    pub async fn resume<S: Shared>(&mut self, store: &S) {
        self.clear_block();
        self.run(store).await;
    }

    /// Queues the unstored events and runs the queue.
    ///
    /// # Errors
    /// As for [`Importer::queue_unimported`].
    pub async fn import_all<S: Shared>(&mut self, store: &S) -> Result<(), ImportError> {
        self.queue_unimported(store).await?;
        self.run(store).await;
        Ok(())
    }

    /// Imports one queued event: counts it done, or logs it failed. Returns the reason to stop at, if any.
    async fn step<S: Shared>(&mut self, store: &S, id: i64) -> Option<ImportReason> {
        match self.import_one(store, id).await {
            Ok(_) => {
                self.progress.done += 1;
                None
            }
            Err(error) => self.failed(id, &error),
        }
    }

    /// Logs a failed event and counts it: the reason the run stops at, or `None` when the event is skipped.
    fn failed(&mut self, id: i64, error: &ImportError) -> Option<ImportReason> {
        let reason = error.reason();
        if reason.stops_run() {
            tracing::warn!(target: LOG, id, kind = error.kind(), ?reason, "TCG+ import stopped");
            return Some(reason);
        }
        tracing::warn!(target: LOG, id, kind = error.kind(), ?reason, "TCG+ event skipped");
        self.progress.skipped += 1;
        None
    }

    /// Takes the head event off the queue and keeps the queue.
    fn advance(&mut self) -> Result<(), ImportError> {
        if !self.ids.is_empty() {
            self.ids.remove(0);
        }
        self.keep_queue()
    }

    /// Saves the queue; a failure is an error the run stops at.
    pub(crate) fn keep_queue(&self) -> Result<(), ImportError> {
        self.queue.save(&self.ids).map_err(ImportError::Keep)
    }
}
