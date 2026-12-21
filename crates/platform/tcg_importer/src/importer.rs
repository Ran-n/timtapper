/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.566500
+ Revised: 	2026/12/21 15:24:53.639127
*/

//! The importer: one event's import or refresh, the listing, and the "import all" run over a persisted queue. A run
//! takes one event at a time (each call paced by the client), stops at the first refusal that won't clear by itself
//! (blocked, signed out, unreachable, or a save that failed) and keeps that event at the head of the queue for a
//! resume; any other failure skips the event and counts it.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use timtapper_clock::{now_iso_utc, now_unix};
use timtapper_events::{Refusal, StandingRow, StoreError};
use timtapper_tcg_import::{ImportReason, Mapped, TcgEvent, map_event, standings_of};
use timtapper_tcg_plus::{TcgPlus, TcgPlusError};

use crate::{
    LOG,
    error::ImportError,
    gather::gather,
    list::{Listing, all_events, imported_ids, listing},
    queue::Queue,
    save::{Saved, save},
    shared::Shared,
    token::TokenVault,
};

/// What one import or refresh did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Imported {
    /// The stored event's id.
    pub event_id: i64,
    /// Whether it was new (false: refreshed).
    pub created: bool,
    /// The rounds stored with it.
    pub rounds: usize,
    /// Rounds the mapping skipped (no usable number).
    pub skipped_rounds: u32,
    /// Rounds whose counts contradict TCG+'s result (TCG+'s result is kept).
    pub contradicted_rounds: u32,
}

/// Where a run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    /// Nothing has run yet.
    Idle,
    /// Working through the queue.
    Running,
    /// Stopped at an event, which stays queued: [`Importer::resume`] carries on (after [`Importer::replace_client`] when
    /// the sign-in is what expired).
    Stopped(ImportReason),
    /// Cancelled by the person; the queue is kept.
    Cancelled,
    /// The queue is empty.
    Finished,
}

/// The "import all" progress: events done and skipped out of the batch's total, and the one being imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// The batch's events: done, skipped, and still queued.
    pub total: usize,
    /// Events imported (created or refreshed).
    pub done: usize,
    /// Events skipped for a reason other than a stop (for example a battle royale, or one TCG+ won't give).
    pub skipped: usize,
    /// The event being imported, when one is.
    pub current: Option<i64>,
    /// Where the run is.
    pub state: RunState,
}

/// Cancels the run in progress from anywhere (another task, a button): a run checks it before each event.
#[derive(Debug, Clone)]
pub struct Canceller(Arc<AtomicBool>);

impl Canceller {
    /// Asks the run to stop before its next event. Clear again when the next run starts.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// Imports TCG+ events into the store.
pub struct Importer<V: TokenVault, Q: Queue> {
    tcg: TcgPlus,
    vault: V,
    queue: Q,
    ids: Vec<i64>,
    known_leader: Box<dyn Fn(&str) -> bool>,
    on_progress: Box<dyn Fn(&Progress)>,
    cancel: Canceller,
    progress: Progress,
}

/// The stamp the answers are kept under: UTC, `YYYY-MM-DD HH:MM:SS`.
fn stamp() -> String {
    now_iso_utc().replace('T', " ").chars().take(19).collect()
}

/// The store write for a mapped event: the event, then its standings as the round they are.
fn write(
    store: &mut dyn timtapper_events::EventStore,
    gathered: &TcgEvent,
    mapped: &Mapped,
) -> Result<Saved, StoreError> {
    let rows: Vec<StandingRow> = standings_of(&gathered.standings);
    save(store, &mapped.event, &rows, gathered.swiss_rounds)
}

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// An importer for `tcg`, with the saved token `vault` and the queue `queue` (its queued ids are loaded now).
    #[must_use]
    pub fn new(tcg: TcgPlus, vault: V, queue: Q) -> Self {
        let ids = queue.load();
        let progress = Progress {
            total: ids.len(),
            done: 0,
            skipped: 0,
            current: None,
            state: RunState::Idle,
        };
        Self {
            tcg,
            vault,
            queue,
            ids,
            known_leader: Box::new(|_| false),
            on_progress: Box::new(|_| {}),
            cancel: Canceller(Arc::new(AtomicBool::new(false))),
            progress,
        }
    }

    /// Which card codes are leaders in the catalogue: a deck's leader that isn't one is left out.
    #[must_use]
    pub fn with_leaders(mut self, known: impl Fn(&str) -> bool + 'static) -> Self {
        self.known_leader = Box::new(known);
        self
    }

    /// Called with the progress after each step of a run.
    #[must_use]
    pub fn on_progress(mut self, observer: impl Fn(&Progress) + 'static) -> Self {
        self.on_progress = Box::new(observer);
        self
    }

    /// The handle that cancels a run.
    #[must_use]
    pub fn canceller(&self) -> Canceller {
        self.cancel.clone()
    }

    /// The progress as it stands.
    #[must_use]
    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    fn notify(&self) {
        (self.on_progress)(&self.progress);
    }

    /// Counts the batch: the events done and skipped, and those still queued.
    fn recount(&mut self) {
        self.progress.total = self.progress.done + self.progress.skipped + self.ids.len();
    }

    /// Imports event `id` (created, or merged into the one stored) with its standings.
    ///
    /// # Errors
    /// [`ImportError`]: TCG+ refused or couldn't answer, the event has no day, or the store refused it.
    pub async fn import_one<S: Shared>(&mut self, store: &S, id: i64) -> Result<Imported, ImportError> {
        let started = now_unix();
        let gathered = self.gather_refreshing(id).await?;
        let mapped = map_event(&gathered, &*self.known_leader)?;
        let saved = store.with(|s| write(s, &gathered, &mapped))?;
        store.keep().await.map_err(ImportError::Store)?;
        let rounds = mapped.event.rounds.len();
        tracing::info!(
            target: LOG,
            id,
            created = saved.created,
            rounds,
            skipped_rounds = mapped.skipped_rounds,
            contradicted_rounds = mapped.contradicted_rounds,
            seconds = now_unix() - started,
            "TCG+ event stored"
        );
        Ok(Imported {
            event_id: saved.event_id,
            created: saved.created,
            rounds,
            skipped_rounds: mapped.skipped_rounds,
            contradicted_rounds: mapped.contradicted_rounds,
        })
    }

    /// Refreshes the TCG+ event stored as `event_id`.
    ///
    /// # Errors
    /// [`ImportError`] as for [`Importer::import_one`]; a manual event is refused (it has no TCG+ event to refresh).
    pub async fn refresh<S: Shared>(&mut self, store: &S, event_id: i64) -> Result<Imported, ImportError> {
        let stored = store.with(|s| s.event(event_id))?;
        let id = stored
            .tcg_plus_event_id
            .ok_or(StoreError::Refused(Refusal::NotFromTcgPlus(event_id)))?;
        self.import_one(store, id).await
    }

    /// The player's TCG+ events, each marked when it is already stored.
    ///
    /// # Errors
    /// [`ImportError`] when TCG+ refuses the list or the store can't be read.
    pub async fn listing<S: Shared>(&mut self, store: &S) -> Result<Vec<Listing>, ImportError> {
        let events = match all_events(&self.tcg).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                all_events(&self.tcg).await?
            }
            other => other?,
        };
        let stored = store.with(|s| imported_ids(s))?;
        Ok(listing(events, &stored))
    }

    /// Queues every TCG+ event not yet stored (behind what is queued already) and keeps the queue. When the queue was
    /// empty, the batch's counts start again. Returns how many were queued.
    ///
    /// # Errors
    /// [`ImportError`] as for [`Importer::listing`], or [`ImportError::Keep`] when the queue can't be saved.
    pub async fn queue_unimported<S: Shared>(&mut self, store: &S) -> Result<usize, ImportError> {
        let listed = self.listing(store).await?;
        let fresh: Vec<i64> = listed
            .iter()
            .filter(|event| !event.imported && !self.ids.contains(&event.id))
            .map(|event| event.id)
            .collect();
        if self.ids.is_empty() {
            self.progress.done = 0;
            self.progress.skipped = 0;
        }
        self.ids.extend(&fresh);
        self.keep_queue()?;
        self.recount();
        self.notify();
        tracing::info!(target: LOG, queued = fresh.len(), listed = listed.len(), "TCG+ events queued");
        Ok(fresh.len())
    }

    /// Imports the queue, one event at a time, until it is empty, cancelled or stopped. Clears any cancel from before.
    pub async fn run<S: Shared>(&mut self, store: &S) {
        self.cancel.0.store(false, Ordering::SeqCst);
        self.progress.state = RunState::Running;
        self.recount();
        self.notify();
        let started = now_unix();
        let end = self.drain(store).await;
        self.progress.state = end;
        self.progress.current = None;
        self.notify();
        tracing::info!(
            target: LOG,
            done = self.progress.done,
            skipped = self.progress.skipped,
            queued = self.ids.len(),
            state = ?end,
            seconds = now_unix() - started,
            "TCG+ import run ended"
        );
    }

    /// Puts in a client for a new sign-in, after a stop at an expired one: the token it was made with is the one to use.
    pub fn replace_client(&mut self, tcg: TcgPlus) {
        self.tcg = tcg;
    }

    /// Clears a block TCG+ put on the calls, then runs the queue on from the event it stopped at.
    pub async fn resume<S: Shared>(&mut self, store: &S) {
        self.tcg.clear_block();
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

    /// Works through the queue; returns why it ended.
    async fn drain<S: Shared>(&mut self, store: &S) -> RunState {
        loop {
            if self.cancel.0.load(Ordering::SeqCst) {
                return RunState::Cancelled;
            }
            let Some(&id) = self.ids.first() else {
                return RunState::Finished;
            };
            self.progress.current = Some(id);
            self.notify();
            if let Some(reason) = self.step(store, id).await {
                return RunState::Stopped(reason);
            }
            if let Err(error) = self.advance() {
                tracing::error!(target: LOG, kind = error.kind(), "the TCG+ queue couldn't be saved");
                return RunState::Stopped(ImportReason::NotKept);
            }
            self.notify();
        }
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
    fn keep_queue(&self) -> Result<(), ImportError> {
        self.queue.save(&self.ids).map_err(ImportError::Keep)
    }

    /// Imports `id`, renewing the sign-in once when TCG+ says it has expired.
    async fn gather_refreshing(&mut self, id: i64) -> Result<TcgEvent, ImportError> {
        match gather(&self.tcg, id, stamp()).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                gather(&self.tcg, id, stamp()).await.map_err(ImportError::from)
            }
            other => other.map_err(ImportError::from),
        }
    }

    /// Exchanges the session token for a new one and saves it.
    async fn renew(&mut self) -> Result<(), ImportError> {
        self.tcg.refresh_token().await?;
        self.vault.save(&self.tcg.token()).map_err(ImportError::Keep)?;
        tracing::info!(target: LOG, "TCG+ sign-in renewed");
        Ok(())
    }
}
