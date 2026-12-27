/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.566500
+ Revised: 	2026/12/27 06:08:10.272583
*/

//! The importer's core: one event's import or refresh with its standings, and the types the run and the listing share.
//! The listing and the queue it fills are in `browse.rs`; the import-all run is in `run.rs`.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use timtapper_clock::now_iso_utc;
use timtapper_events::{Refusal, StoreError};
use timtapper_tcg_import::ImportReason;
use timtapper_tcg_plus::{TcgPlus, TcgPlusError};

use crate::{
    LOG,
    ask::{Pending, store_pending},
    error::ImportError,
    gather::gather,
    queue::Queue,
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
    /// The events set aside to be checked and not yet answered (the check list's length).
    pub checking: usize,
}

/// Cancels the run in progress from anywhere (another task, a button): a run checks it before each event.
#[derive(Debug, Clone)]
pub struct Canceller(Arc<AtomicBool>);

impl Canceller {
    /// Asks the run to stop before its next event. Clear again when the next run starts.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Whether a cancel was asked for and not yet cleared.
    pub(crate) fn asked(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    /// Clears a cancel asked before.
    pub(crate) fn clear(&self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// The set an event of a day was played in (see [`Importer::with_sets`]).
pub type SetOfDay = dyn Fn(&str) -> Option<String>;

/// Imports TCG+ events into the store.
pub struct Importer<V: TokenVault, Q: Queue> {
    pub(crate) tcg: TcgPlus,
    pub(crate) vault: V,
    pub(crate) queue: Q,
    pub(crate) ids: Vec<i64>,
    pub(crate) known_leader: Box<dyn Fn(&str) -> bool>,
    pub(crate) set_on_day: Box<SetOfDay>,
    pub(crate) on_progress: Box<dyn Fn(&Progress)>,
    pub(crate) cancel: Canceller,
    pub(crate) progress: Progress,
    /// When the current run began (for its log line).
    pub(crate) run_started: i64,
    /// The event gathered for a question the person hasn't answered (see [`Importer::import_asking`]).
    pub(crate) pending: Option<Pending>,
    /// The TCG+ ids set aside for a check: they may already be stored by hand (item 49).
    pub(crate) check: Vec<i64>,
}

/// The stamp the answers are kept under: UTC, `YYYY-MM-DD HH:MM:SS`.
fn stamp() -> String {
    now_iso_utc().replace('T', " ").chars().take(19).collect()
}

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// An importer for `tcg`, with the saved token `vault` and the queue `queue` (its queued ids are loaded now).
    #[must_use]
    pub fn new(tcg: TcgPlus, vault: V, queue: Q) -> Self {
        let ids = queue.load();
        let check = queue.load_check();
        let progress = Progress {
            total: ids.len(),
            done: 0,
            skipped: 0,
            current: None,
            state: RunState::Idle,
            checking: check.len(),
        };
        Self {
            tcg,
            vault,
            queue,
            ids,
            known_leader: Box::new(|_| false),
            set_on_day: Box::new(|_| None),
            on_progress: Box::new(|_| {}),
            cancel: Canceller(Arc::new(AtomicBool::new(false))),
            progress,
            run_started: 0,
            pending: None,
            check,
        }
    }

    /// Which card codes are leaders in the catalogue: a deck's leader that isn't one is left out.
    #[must_use]
    pub fn with_leaders(mut self, known: impl Fn(&str) -> bool + 'static) -> Self {
        self.known_leader = Box::new(known);
        self
    }

    /// The set an event of a day (`YYYY-MM-DD`) was played in, when the catalogue knows one: an imported event takes it.
    #[must_use]
    pub fn with_sets(mut self, set_on_day: impl Fn(&str) -> Option<String> + 'static) -> Self {
        self.set_on_day = Box::new(set_on_day);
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

    pub(crate) fn notify(&self) {
        (self.on_progress)(&self.progress);
    }

    /// The TCG+ ids set aside to be checked, in order (see [`crate::possible_twins`]).
    #[must_use]
    pub fn checking(&self) -> &[i64] {
        &self.check
    }

    /// Takes event `tcg_id` off the check list (it was imported, merged or kept), and keeps the list.
    ///
    /// # Errors
    /// [`ImportError::Keep`] when the list can't be saved.
    pub fn check_done(&mut self, tcg_id: i64) -> Result<(), ImportError> {
        if self.check.contains(&tcg_id) {
            self.check.retain(|id| *id != tcg_id);
            self.keep_check()?;
            self.recount();
            self.notify();
        }
        Ok(())
    }

    /// Saves the check list; a failure is an error the caller reports.
    pub(crate) fn keep_check(&self) -> Result<(), ImportError> {
        self.queue.save_check(&self.check).map_err(ImportError::Keep)
    }

    /// Counts the batch: the events done and skipped, and those still queued; and the events set aside to be checked.
    pub(crate) fn recount(&mut self) {
        self.progress.total = self.progress.done + self.progress.skipped + self.ids.len();
        self.progress.checking = self.check.len();
    }

    /// Imports event `id` (created, or merged into the one stored) with its standings. Unlike [`Importer::import_asking`]
    /// it never asks: it is the run's import and a refresh.
    ///
    /// # Errors
    /// [`ImportError`]: TCG+ refused or couldn't answer, the event has no day, or the store refused it.
    pub async fn import_one<S: Shared>(&mut self, store: &S, id: i64) -> Result<Imported, ImportError> {
        let pending = self.gather_pending(id).await?;
        store_pending(store, &pending).await
    }

    /// Refreshes the TCG+ event stored as `event_id`.
    ///
    /// # Errors
    /// [`ImportError`] as for [`Importer::import_one`]; a manual event is refused (it has no TCG+ event to refresh), and so is
    /// one deleted while it was being read.
    pub async fn refresh<S: Shared>(&mut self, store: &S, event_id: i64) -> Result<Imported, ImportError> {
        let stored = store.with(|s| s.event(event_id))?;
        let id = stored
            .tcg_plus_event_id
            .ok_or(StoreError::Refused(Refusal::NotFromTcgPlus(event_id)))?;
        let pending = self.gather_pending(id).await?;
        // deleted while it was being read: a refresh never brings an event back
        store.with(|s| s.event(event_id))?;
        store_pending(store, &pending).await
    }

    /// Puts in a client for a new sign-in, after a stop at an expired one: the token it was made with is the one to use.
    pub fn replace_client(&mut self, tcg: TcgPlus) {
        self.tcg = tcg;
    }

    /// Clears the block TCG+ put on the calls, so the next call is made.
    pub fn clear_block(&self) {
        self.tcg.clear_block();
    }

    /// Imports `id`, renewing the sign-in once when TCG+ says it has expired.
    pub(crate) async fn gather_refreshing(&mut self, id: i64) -> Result<timtapper_tcg_import::TcgEvent, ImportError> {
        match gather(&self.tcg, id, stamp()).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                gather(&self.tcg, id, stamp()).await.map_err(ImportError::from)
            }
            other => other.map_err(ImportError::from),
        }
    }

    /// Exchanges the session token for a new one and saves it.
    pub(crate) async fn renew(&mut self) -> Result<(), ImportError> {
        self.tcg.refresh_token().await?;
        self.vault.save(&self.tcg.token()).map_err(ImportError::Keep)?;
        tracing::info!(target: LOG, "TCG+ sign-in renewed");
        Ok(())
    }
}
