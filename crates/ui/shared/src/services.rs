/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:45.954965
+ Revised: 	2026/12/20 02:24:05.229570
*/

//! What the app hands every screen (the Python app's (1.5.0) `ui/context.py`'s repositories, preferences and leader
//! updates): the one database, remembered settings, where leader pictures come from and the leader update. The app
//! wires the real ones in its composition root; tests wire stand-ins. Screens never open a database or a file
//! themselves.
//!
//! Data flows one way: a screen reads through [`Services::read`] (which subscribes it to changes) and writes through
//! [`Services::write`], which bumps the revision every reader watches and keeps the database for the next run.

use std::{future::Future, pin::Pin, rc::Rc};

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_events::{Event, StoreError};
use timtapper_i18n::Lang;
use timtapper_stats::Filters;
use timtapper_storage::SharedStore;

use crate::{NoticeOnce, Reporter, tell_not_kept};

/// Remembered settings: text values by key (`timtapper-prefs` in the app).
pub trait SettingsStore {
    /// The value under `key`, if one was saved and can be read.
    fn get(&self, key: &str) -> Option<String>;

    /// Remember `value` under `key`.
    ///
    /// # Errors
    /// A sentence for the log when it can't be written; the caller tells the person it applies until a restart.
    fn set(&self, key: &str, value: &str) -> Result<(), String>;
}

/// Where a leader's picture comes from: the downloaded portrait, else the one bundled with the build.
pub trait Portraits {
    /// An image source (a URL or a data URL) for the leader with card code `code`; `None` when there is no picture.
    fn src(&self, code: &str) -> Option<String>;
}

/// A future the UI awaits on its own thread.
pub type LocalFuture<T> = Pin<Box<dyn Future<Output = T>>>;

/// What an on-demand leader update did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeadersUpdated {
    /// Leaders that weren't in the catalogue.
    pub added: usize,
    /// Leaders whose name or colours changed.
    pub updated: usize,
    /// New leaders whose picture couldn't be downloaded.
    pub failed_portraits: usize,
}

/// Why a leader update failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaderUpdateError {
    /// The download failed: no connection, or the server refused. The text is for the log.
    Network(String),
    /// The database refused to keep the catalogue: the store's own reason, which the notice says in the person's
    /// language.
    Store(StoreError),
    /// Anything else (the bundled list, the source, the pictures' folder); the text is for the log only, and the notice
    /// says it in the person's language without it.
    Other(String),
}

/// The leader catalogue update Settings runs on demand (the Python app's (1.5.0) `ui/leader_updates.py`).
pub trait LeaderUpdates {
    /// Download the catalogue and bring the database up to date.
    fn run(&self, store: SharedStore) -> LocalFuture<Result<LeadersUpdated, LeaderUpdateError>>;
}

/// Which stats card to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsCardKind {
    /// The overall summary.
    Summary,
    /// The matchup table.
    Matchups,
}

/// A stats card: which one, over which events, narrowed how, and in which language.
#[derive(Debug, Clone, PartialEq)]
pub struct StatsCardRequest {
    /// Summary or matchups.
    pub kind: StatsCardKind,
    /// Every event; the card applies `filters`.
    pub events: Vec<Event>,
    /// The Stats tab's filters.
    pub filters: Filters,
    /// The filters in words, e.g. "Playing Nami · Locals".
    pub scope: String,
    /// The reader's language.
    pub lang: Lang,
}

/// The share cards, drawn with the catalogue's colours and the leaders' pictures (the Python app's (1.5.0)
/// `share/render.py`).
pub trait CardPainter {
    /// `event`'s result card as PNG bytes, worded in `lang`.
    fn event_card(&self, event: Event, lang: Lang) -> LocalFuture<Result<Vec<u8>, String>>;

    /// A stats card as PNG bytes.
    fn stats_card(&self, request: StatsCardRequest) -> LocalFuture<Result<Vec<u8>, String>>;
}

/// Everything a screen reaches outside itself. Provided once by the app; read with [`use_services`].
#[derive(Clone)]
pub struct Services {
    /// The app's one database.
    pub store: SharedStore,
    /// Remembered settings.
    pub settings: Rc<dyn SettingsStore>,
    /// Leader pictures.
    pub portraits: Rc<dyn Portraits>,
    /// The on-demand leader update.
    pub leader_updates: Rc<dyn LeaderUpdates>,
    /// The share cards.
    pub cards: Rc<dyn CardPainter>,
    /// Bumped after every write; every reader watches it.
    pub revision: Signal<u64>,
    /// Whether the notice that this tab stopped saving has been told; shared by the clones, so the tab says it once.
    pub stale_notice: NoticeOnce,
    /// Set once this tab has stopped saving because another tab saved first; the stale banner shows while it is set,
    /// until the page is reloaded.
    pub tab_stale: Signal<bool>,
}

impl Services {
    /// Reads from the database, subscribing the calling component to later writes.
    pub fn read<T>(&self, read: impl FnOnce(&SharedStore) -> T) -> T {
        let _ = (self.revision)();
        read(&self.store)
    }

    /// Writes to the database: every reader redraws, and the database is kept for the next run (in the browser's
    /// storage on the web; [`Services::changed`] reports a failure there).
    ///
    /// # Errors
    /// What the store refused or failed with; nothing was changed then.
    pub fn write<T>(&self, write: impl FnOnce(&mut SharedStore) -> Result<T, StoreError>) -> Result<T, StoreError> {
        let mut store = self.store.clone();
        let out = write(&mut store)?;
        self.changed();
        Ok(out)
    }

    /// Shows the stale banner when `error` is [`StoreError::Stale`]: every path that meets a refused save calls it.
    pub fn met(&self, error: &StoreError) {
        if matches!(error, StoreError::Stale) {
            let mut stale = self.tab_stale;
            stale.set(true);
        }
    }

    /// Tells every reader the database changed, for a change its caller has already kept (or failed to keep, and told
    /// the person): nothing is saved again here.
    pub fn refresh(&self) {
        let mut revision = self.revision;
        revision += 1;
    }

    /// Tells every reader the database changed (after a write made outside [`Services::write`]) and keeps it. Called
    /// from a screen's own scope, where the failure notice can be found.
    pub fn changed(&self) {
        self.changed_reporting(Reporter::here());
    }

    /// [`Services::changed`] for a task that outlives its screen: `reporter` was taken from the screen's scope before
    /// the task started, since a task in the root scope can't find the shell's contexts.
    pub fn changed_reporting(&self, reporter: Reporter) {
        let mut revision = self.revision;
        revision += 1;
        let store = self.store.clone();
        let notice = self.stale_notice.clone();
        let services = self.clone();
        // spawn_forever, not spawn: a task spawned by a component is dropped when it unmounts, and Delete event
        // navigates away right after its write, so the save would never run
        spawn_forever(async move {
            let Err(e) = store.keep().await else {
                return;
            };
            services.met(&e);
            tell_not_kept(reporter, &notice, &e);
        });
    }
}

/// What the app's background tasks (the leader catalogue's daily check, the start's install) leave for the shell: a
/// count they bump when they change the database, and the store's refusal of a change that could not be kept, which
/// the shell tells the person once (and then takes away). The shell watches both from its own scope, where a failed
/// keep can reach the notifier.
#[derive(Clone, Copy, PartialEq)]
pub struct BackgroundChange {
    /// Bumped after a background change.
    pub count: Signal<u64>,
    /// Set when the change could not be kept; set it before bumping `count`.
    pub not_kept: Signal<Option<StoreError>>,
}

/// The app's [`Services`].
///
/// # Panics
/// Outside the app, which provides them.
#[must_use]
pub fn use_services() -> Services {
    use_context()
}

/// The leader pictures.
#[must_use]
pub fn use_portraits() -> Rc<dyn Portraits> {
    use_services().portraits
}
