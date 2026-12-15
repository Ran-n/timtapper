/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:26.653703
+ Revised: 	2026/12/15 20:08:51.761379
*/

//! One database for the whole app, shared by every screen and the background leader check. Each call borrows the
//! store only for itself, so an async task that awaits the network between two calls (the leader update) never
//! holds it while a screen reads. Dioxus runs on one thread, so a `RefCell` is enough.

#[cfg(target_arch = "wasm32")]
use std::cell::Cell;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use timtapper_catalog::{Leader, LeaderRecord, LeaderStore, Upserted};
use timtapper_events::{
    Event, EventChange, EventStore, EventType, GameChange, LeaderRef, NewEvent, NewRound, Round, RoundAt, RoundChange,
    StoreError,
};

use crate::keep::KeepQueue;
#[cfg(feature = "test-probes")]
use crate::probes::{Failures, Reads};
use crate::{SqliteStore, Write};

/// A handle on the app's one [`SqliteStore`]; clones share it.
#[derive(Clone)]
pub struct SharedStore {
    store: Rc<RefCell<SqliteStore>>,
    /// The writes a test makes fail.
    #[cfg(feature = "test-probes")]
    failures: Failures,
    /// How often a test saw the catalogue read.
    #[cfg(feature = "test-probes")]
    leader_reads: Reads,
    /// The web: the revision of the browser's copy this database was loaded at (or last saved as); the base of the
    /// next save. Shared by the clones, as the database is.
    #[cfg(target_arch = "wasm32")]
    revision: Rc<Cell<u64>>,
    /// Orders the saves of this page, so one never starts on a revision another is replacing.
    keeps: Rc<KeepQueue>,
}

impl SharedStore {
    /// Shares `store`.
    #[must_use]
    pub fn new(store: SqliteStore) -> Self {
        Self {
            store: Rc::new(RefCell::new(store)),
            #[cfg(feature = "test-probes")]
            failures: Failures::default(),
            #[cfg(feature = "test-probes")]
            leader_reads: Reads::default(),
            #[cfg(target_arch = "wasm32")]
            revision: Rc::new(Cell::new(0)),
            keeps: Rc::new(KeepQueue::default()),
        }
    }

    /// Records the revision the browser's copy was loaded at, so the first save is checked against it. Nothing to do
    /// off the web, where the database is a file.
    #[cfg(target_arch = "wasm32")]
    pub fn loaded_at(&self, revision: u64) {
        self.revision.set(revision);
    }

    /// Records the revision the browser's copy was loaded at. Nothing to do off the web, where the database is a file.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn loaded_at(&self, _revision: u64) {}

    /// Makes the next `write` of this kind fail with `error` and change nothing (feature `test-probes`, for the
    /// UI crates' tests).
    #[cfg(feature = "test-probes")]
    pub fn fail_next(&self, write: Write, error: StoreError) {
        self.failures.push(write, error);
    }

    /// How many times the leader catalogue was read so far (feature `test-probes`, for the UI crates' tests).
    #[cfg(feature = "test-probes")]
    #[must_use]
    pub fn leader_reads(&self) -> usize {
        self.leader_reads.count()
    }

    /// The error a test queued for `write`, if any; always `Ok` in the app.
    #[cfg_attr(
        not(feature = "test-probes"),
        expect(clippy::unused_self, clippy::unnecessary_wraps, reason = "only tests queue failures")
    )]
    fn check(&self, write: Write) -> Result<(), StoreError> {
        #[cfg(feature = "test-probes")]
        return self.failures.check(write);
        #[cfg(not(feature = "test-probes"))]
        {
            let _ = write;
            Ok(())
        }
    }

    /// Replaces every event with a backup's; see [`SqliteStore::import_backup`].
    ///
    /// # Errors
    /// As [`SqliteStore::import_backup`].
    pub fn import_backup(&self, data: &[u8]) -> Result<usize, crate::ImportError> {
        self.store.borrow_mut().import_backup(data)
    }

    /// Keeps the database for the next run. A file needs nothing (SQLite writes it as it goes); on the web the
    /// database lives in memory and its bytes go to the browser's storage. Call it after every write. Saves run one
    /// at a time: a call made during a save is kept by one follow-up save of the bytes as they are then.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the browser refuses the bytes; the change stays in memory for this visit.
    pub async fn keep(&self) -> Result<(), StoreError> {
        self.keeps.keep(|| self.save_to_browser()).await
    }

    /// Saves the bytes now, on the web, against the revision the last save left.
    #[cfg(not(target_arch = "wasm32"))]
    #[expect(
        clippy::unused_async,
        reason = "one signature on every target; the web one awaits IndexedDB"
    )]
    async fn save_to_browser(&self) -> Result<(), StoreError> {
        Ok(())
    }

    /// Saves the bytes now: to the browser's storage, if no other tab saved since this one loaded (or last saved) it.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the browser refuses the bytes or another tab saved first.
    #[cfg(target_arch = "wasm32")]
    async fn save_to_browser(&self) -> Result<(), StoreError> {
        let bytes = self.store.borrow_mut().to_bytes()?;
        let saved = crate::browser::save(&bytes, self.revision.get()).await.map_err(|e| {
            tracing::error!(%e, "the database was not saved to browser storage");
            StoreError::Database(e.to_string())
        })?;
        self.revision.set(saved);
        Ok(())
    }
}

impl EventStore for SharedStore {
    fn events(&self) -> Result<Vec<Event>, StoreError> {
        self.store.borrow().events()
    }

    fn event(&self, id: i64) -> Result<Event, StoreError> {
        self.store.borrow().event(id)
    }

    fn create_event(&mut self, new: &NewEvent) -> Result<Event, StoreError> {
        self.check(Write::CreateEvent)?;
        self.store.borrow_mut().create_event(new)
    }

    fn update_event(&mut self, id: i64, change: &EventChange) -> Result<Event, StoreError> {
        self.check(Write::UpdateEvent)?;
        self.store.borrow_mut().update_event(id, change)
    }

    fn delete_event(&mut self, id: i64) -> Result<(), StoreError> {
        self.check(Write::DeleteEvent)?;
        self.store.borrow_mut().delete_event(id)
    }

    fn add_round(&mut self, event_id: i64, new: &NewRound) -> Result<Round, StoreError> {
        self.check(Write::AddRound)?;
        self.store.borrow_mut().add_round(event_id, new)
    }

    fn update_round(&mut self, at: RoundAt, change: &RoundChange) -> Result<Round, StoreError> {
        self.check(Write::UpdateRound)?;
        self.store.borrow_mut().update_round(at, change)
    }

    fn update_game(&mut self, at: RoundAt, game_no: u8, change: &GameChange) -> Result<Round, StoreError> {
        self.check(Write::UpdateGame)?;
        self.store.borrow_mut().update_game(at, game_no, change)
    }

    fn delete_round(&mut self, at: RoundAt) -> Result<(), StoreError> {
        self.check(Write::DeleteRound)?;
        self.store.borrow_mut().delete_round(at)
    }

    fn names_of_type(&self, event_type: EventType, except: Option<i64>) -> Result<Vec<String>, StoreError> {
        self.store.borrow().names_of_type(event_type, except)
    }

    fn last_used_leader(&self) -> Result<Option<LeaderRef>, StoreError> {
        self.store.borrow().last_used_leader()
    }
}

impl LeaderStore for SharedStore {
    type Error = StoreError;

    fn upsert_leaders(&mut self, records: &[LeaderRecord]) -> Result<Upserted, StoreError> {
        self.store.borrow_mut().upsert_leaders(records)
    }

    fn set_releases(&mut self, releases: &BTreeMap<String, String>) -> Result<usize, StoreError> {
        self.store.borrow_mut().set_releases(releases)
    }

    fn release_dates(&self) -> Result<BTreeMap<String, String>, StoreError> {
        self.store.borrow().release_dates()
    }

    fn leaders(&self) -> Result<Vec<Leader>, StoreError> {
        #[cfg(feature = "test-probes")]
        self.leader_reads.note();
        self.store.borrow().leaders()
    }
}
