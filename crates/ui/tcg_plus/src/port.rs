/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.429634
+ Revised: 	2026/12/27 06:08:11.629514
*/

//! What the TCG+ screens ask of the app: the sign-in, the listing, the import run and the live refresh. The app does
//! the calls (paced, one at a time) and keeps the tokens; the screens only show what the port reports. The port is
//! provided as an `Rc<dyn TcgPlusPort>` context on native targets; on the web none is, and nothing here shows.

use std::{rc::Rc, time::Duration};

use dioxus::prelude::*;
use timtapper_i18n::Lang;
use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, ImportReason, WithdrawAnswer};
use timtapper_ui_shared::LocalFuture;

use crate::keep_running::WorkNote;
use crate::upcoming::UpcomingView;

/// The player's TCG+ account as shown: the name and member number (kept on the device for offline use).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The player's name on TCG+.
    pub name: Option<String>,
    /// The member number, as TCG+ writes it.
    pub member: Option<String>,
}

/// One of the player's TCG+ events, as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcgRow {
    /// TCG+'s id of the event.
    pub tcg_id: i64,
    /// The event's name (its series title, or a placeholder when TCG+ gives none).
    pub title: String,
    /// The store or organiser, when given.
    pub store: Option<String>,
    /// The day it starts (`YYYY-MM-DD`), when given.
    pub date: Option<String>,
    /// When it starts (`YYYY-MM-DD HH:MM:SS`, local), when given.
    pub start: Option<String>,
    /// The stored event's id, once it is imported.
    pub stored: Option<i64>,
    /// Whether it starts today (an event that may still be running).
    pub today: bool,
    /// Set aside to be checked: Import all found a hand-made event of its day, so it is not imported until the person
    /// answers (item 49).
    pub check: bool,
}

/// The kept list as the screen shows it: its rows, when it was last read, and whether older events remain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListingView {
    /// The rows: entered events first, then past ones, newest first.
    pub rows: Vec<TcgRow>,
    /// When the list was last read from TCG+ (`YYYY-MM-DD HH:MM`, local), when it ever was.
    pub updated: Option<String>,
    /// Whether TCG+ has older past events not yet loaded.
    pub more: bool,
}

/// Where the import run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunPhase {
    /// Nothing has run yet.
    Idle,
    /// Working through the queue.
    Running,
    /// Reading the event list before it is queued (the page being read, from 1).
    Reading(u32),
    /// Stopped at an event, which stays queued for a resume.
    Stopped(ImportReason),
    /// Cancelled by the person; the queue is kept.
    Cancelled,
    /// The queue is empty.
    Finished,
}

/// The import run's progress, as the screens show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunView {
    /// Where the run is.
    pub phase: RunPhase,
    /// The events of the batch (done, skipped and still queued).
    pub total: usize,
    /// Events imported.
    pub done: usize,
    /// Events skipped.
    pub skipped: usize,
    /// The title of the event being imported, when one is.
    pub current: Option<String>,
    /// The events set aside to be checked and not yet answered (the run's line says how many, item 58).
    pub checking: usize,
}

impl RunView {
    /// Nothing has run.
    #[must_use]
    pub fn idle() -> Self {
        Self {
            phase: RunPhase::Idle,
            total: 0,
            done: 0,
            skipped: 0,
            current: None,
            checking: 0,
        }
    }
}

/// Who the player faces in a round the live pairing shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairedWith {
    /// A player, by the name TCG+ shows.
    Player(String),
    /// A bye.
    Bye,
    /// An automatic loss.
    Loss,
    /// TCG+ shows no name.
    Unknown,
}

/// What a live check found new on a running event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveUpdate {
    /// A round is paired (first seen now).
    Paired {
        /// The round's number.
        round: u32,
        /// The table, as TCG+ names it.
        table: Option<String>,
        /// The opponent.
        opponent: PairedWith,
    },
    /// The event has ended with the player's placing.
    Ended {
        /// The place.
        place: u32,
        /// The players in the event, when known.
        players: Option<u32>,
    },
}

/// One line of what a merge changes, as the question shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewLine {
    /// A round whose result differs: TCG+'s is used (the results are written `W` or `L`).
    Result {
        /// The round's number.
        round: u32,
        /// The result the hand-made round has.
        yours: String,
        /// The result TCG+ gives.
        theirs: String,
    },
    /// A round TCG+ has that the hand-made event lacks: it is added.
    Added {
        /// The round's number.
        round: u32,
    },
}

/// A hand-made event a TCG+ event may be, as the question lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeOption {
    /// The hand-made event's id.
    pub event_id: i64,
    /// Its name.
    pub name: String,
    /// Its day, `YYYY-MM-DD`.
    pub date: String,
    /// Its leader's card code, when noted.
    pub leader: Option<String>,
    /// How many rounds it has.
    pub rounds: usize,
    /// What a merge changes.
    pub preview: Vec<PreviewLine>,
}

/// The question an import asks: a hand-made event on the same day may be the TCG+ one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeQuestion {
    /// TCG+'s id of the event.
    pub tcg_id: i64,
    /// The candidates, best first.
    pub candidates: Vec<MergeOption>,
}

/// What an import answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportAnswer {
    /// Stored, under this event id.
    Stored(i64),
    /// The person is asked first.
    Ask(MergeQuestion),
}

/// The work the TCG+ screens ask of the app. Every call is for the signed-in player only.
pub trait TcgPlusPort {
    /// Whether a sign-in is saved on this device.
    fn signed_in(&self) -> bool;
    /// The cached account, when signed in (shown offline too).
    fn account(&self) -> Option<Account>;
    /// Whether TCG+ said the sign-in has expired and a renewal didn't renew it (until the next sign-in).
    fn expired(&self) -> Signal<bool>;
    /// Whether a call can be made as the player now: a sign-in is saved and TCG+ hasn't said it expired. Read outside a
    /// screen, so it subscribes to nothing.
    fn usable(&self) -> bool {
        self.signed_in() && !*self.expired().peek()
    }
    /// Whether the live notices are on (a setting, kept on the device).
    fn live_notices(&self) -> bool;
    /// Turns the live notices on or off, and keeps the choice. Turning them on asks the system for the permission the
    /// notices need, where the system has one.
    fn set_live_notices(&self, notices: LiveNotices);
    /// Shows a live notice as a system notification too, on `channel`, titled `title` (outside the app, where the
    /// person can't see the app's own notice).
    fn system_notice(&self, channel: &str, title: &str, text: &str);
    /// Whether the person has the app on screen, where the platform knows it; none where only the page can tell.
    fn on_screen(&self) -> Option<bool>;
    /// Whether the system blocks the app's notifications now (the permission is not granted, or they are switched off
    /// in the system settings).
    fn system_notices_blocked(&self) -> bool;
    /// Whether the sign-in remembers the e-mail the person typed on TCG+'s login page, to fill it in next time (a
    /// setting, off unless the person turned it on).
    fn remember_email(&self) -> bool;
    /// Turns remembering the e-mail on or off. Turning it on keeps the address the last sign-in saw; off forgets it.
    fn set_remember_email(&self, choice: RememberEmail);
    /// Signs in with TCG+'s window; the answer is the text the screens show when it fails (in `lang`).
    fn sign_in(&self, lang: Lang) -> LocalFuture<Result<(), String>>;
    /// Forgets the sign-in, the cached account and the queued imports; imported events stay.
    fn sign_out(&self);
    /// Fetches the account again (for the cache) when signed in.
    fn refresh_account(&self) -> LocalFuture<Result<Account, ImportReason>>;
    /// The kept list, at once (no network): the last list kept on this device, each event marked when it is stored.
    fn listing(&self) -> LocalFuture<Result<ListingView, ImportReason>>;
    /// Reads the first page of each tab and merges it into the kept list (the new events first); the answer is the
    /// list as it now stands. A failure leaves the kept list as it was.
    fn refresh_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>>;
    /// Loads the next page of older past events into the kept list.
    fn older_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>>;
    /// The Upcoming tab: the stores to search around, the radius and the events TCG+ lists near the one chosen. No
    /// sign-in is needed for TCG+'s public search, but the stores come from the person's own events.
    fn upcoming(&self) -> LocalFuture<Result<UpcomingView, ImportReason>>;
    /// Saves the store the Upcoming search is centred on (its name, as the import stores it).
    fn choose_upcoming_store(&self, store: String);
    /// Saves the Upcoming search's radius in kilometres.
    fn choose_upcoming_km(&self, km: u32);
    /// The tab of From TCG+ last open (`tabs::MINE` or `tabs::UPCOMING`; `MINE` when none was saved).
    fn saved_tab(&self) -> String;
    /// Saves the tab open now, so the screen opens on it again.
    fn save_tab(&self, tab: &str);
    /// Imports one event (or refreshes it, when stored). When a hand-made event of its day may be it, the answer is the
    /// question instead, and nothing is stored until [`Self::link`] or [`Self::keep_both`].
    fn import_one(&self, tcg_id: i64) -> LocalFuture<Result<ImportAnswer, ImportReason>>;
    /// Merges TCG+ event `tcg_id` into the hand-made event `event_id` (the person's answer): the event's id.
    fn link(&self, tcg_id: i64, event_id: i64) -> LocalFuture<Result<i64, ImportReason>>;
    /// The questions before entering `event`, for the entry panel (none when TCG+ has no questionnaire for it).
    fn questionnaire(&self, event: i64) -> LocalFuture<Result<EntryForm, ImportReason>>;
    /// Enters `event` with the player's answers, sent once: TCG+'s answer, or its refusal in words.
    fn enter(&self, event: i64, answers: Vec<FormAnswer>) -> LocalFuture<Result<EntryAnswer, ImportReason>>;
    /// Withdraws from `event`, sent once: withdrawn, or done on TCG+'s page when the app has no route for it.
    fn withdraw(&self, event: i64) -> LocalFuture<Result<WithdrawAnswer, ImportReason>>;
    /// Imports TCG+ event `tcg_id` as a new event beside the hand-made one (the person's "Keep both"): its id.
    fn keep_both(&self, tcg_id: i64) -> LocalFuture<Result<i64, ImportReason>>;
    /// Undoes the last merge: both events are put back as they were.
    fn undo_link(&self) -> LocalFuture<Result<(), ImportReason>>;
    /// The entered TCG+ events that start today (the first page of TCG+'s entered tab), each with its stored id when it
    /// is stored already.
    fn entered_today(&self) -> LocalFuture<Result<Vec<TcgRow>, ImportReason>>;
    /// Merges the TCG+ copy stored as `imported_id` into the hand-made event `event_id` (item 49's menu): that event's id.
    fn merge_copy(&self, imported_id: i64, event_id: i64) -> LocalFuture<Result<i64, ImportReason>>;
    /// Refreshes a stored TCG+ event (the follower reads each again by itself, `stale.rs`).
    fn refresh(&self, event_id: i64) -> LocalFuture<Result<(), ImportReason>>;
    /// Queues every event not yet stored and runs the queue in the background; the progress is [`Self::run_view`].
    fn start_run(&self);
    /// Runs the queue on from a stop (after a new sign-in when the sign-in expired).
    fn resume(&self);
    /// The run that lost its connection goes on, from a fresh list: nobody pressed anything, so nothing is asked.
    fn carry_on_run(&self);
    /// Stops the run before its next event.
    fn cancel(&self);
    /// The run's progress, shared by every screen (it outlives the screen that started it).
    fn run_view(&self) -> Signal<RunView>;
    /// The single import now running, by TCG+ id (none when no single import is running), read by every screen.
    fn importing(&self) -> Signal<Option<i64>>;
    /// A live check of a running event: refreshes it and says what is new (a round paired, the event ended).
    fn live_check(&self, event_id: i64) -> LocalFuture<Result<Vec<LiveUpdate>, ImportReason>>;
    /// Keeps the app running out of sight while `work` goes on, or lets it rest again (none).
    fn keep_running(&self, work: Option<&WorkNote>);
    /// When this device first ran a version that reads the stored events again by itself (Unix seconds), noted at the
    /// first call.
    fn reading_since(&self) -> i64;
    /// Waits `duration` (the live refresh's pause; the browser's timer on the web).
    fn wait(&self, duration: Duration) -> LocalFuture<()>;
}

/// Whether the live notices are on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveNotices {
    /// Posted as an event is followed.
    On,
    /// Not posted (the checks go on).
    Off,
}

/// Whether the sign-in remembers the e-mail on TCG+'s login page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RememberEmail {
    /// The e-mail is kept, and filled into the login next time.
    On,
    /// Nothing is kept; a kept e-mail is forgotten.
    Off,
}

/// The port, when the app provides one (native targets).
#[must_use]
pub fn port() -> Option<Rc<dyn TcgPlusPort>> {
    try_consume_context::<Rc<dyn TcgPlusPort>>()
}
