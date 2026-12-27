/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.232856
+ Revised: 	2026/12/27 06:08:09.198574
*/

//! The one owner of the TCG+ client, the importer and the jobs: every command the screens send is handled here, on one
//! task, so the importer (which takes `&mut self`) and its pacer are never shared. Single calls (an import, a refresh,
//! a live check, the account) are served at once when the owner is free, and between two units of background work
//! (a listing page, one step of the import-all run) when it is busy: a single import never waits for a run to end.
//! The listing and the run's steps are in `owner_jobs.rs`.

use std::rc::Rc;

use futures_channel::{mpsc::UnboundedReceiver, oneshot};
use futures_util::StreamExt;

use timtapper_events::EventSnapshot;
use timtapper_storage::SharedStore;
use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, ImportReason, WithdrawAnswer};
use timtapper_tcg_importer::{ImportError, Importer, TokenVault, connect};
use timtapper_tcg_plus::TcgPlus;
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_tcg_plus::{
    Account, ImportAnswer as ScreenAnswer, ListingView, LiveUpdate, RunPhase, RunView, TcgRow, UpcomingView,
};

use super::link::Link;
use super::live;
use super::owner_jobs::{Listed, RunGoing};
use super::owner_merge;
use super::owner_report::{cache_account, known_leader, report};
use super::queue::PrefsQueue;
use super::rows;
use super::sets;
use super::setup::Wiring;
use super::vault::Vault;

/// A command's answer, sent back to the screen that asked.
pub type Reply<T> = oneshot::Sender<Result<T, ImportReason>>;

/// What the screens ask the owner to do.
pub enum Command {
    /// The sign-in changed: the client is built again from the saved token on the next call.
    Reconnect,
    /// The sign-in was forgotten: the client goes, and the queue and the cached account are cleared.
    SignedOut,
    /// The player's TCG+ profile, fetched and cached.
    Account(Reply<Account>),
    /// The kept list, at once (no call).
    Listing(Reply<ListingView>),
    /// The first page of each tab read and merged into the kept list.
    RefreshListing(Reply<ListingView>),
    /// The next page of older past events, kept.
    OlderListing(Reply<ListingView>),
    /// One event imported (or refreshed when stored), or the question asked when a hand-made event may be it.
    ImportOne(i64, Reply<ScreenAnswer>),
    /// A TCG+ event merged into the hand-made event with this id: the event's id.
    Link(i64, i64, Reply<i64>),
    /// A TCG+ event imported as a new event although a hand-made one may be it: the new event's id.
    KeepBoth(i64, Reply<i64>),
    /// The last link or merge undone (the events are put back as they were).
    UndoLink(Reply<()>),
    /// The entered events that start today, as rows (the live follower imports and follows them).
    Entered(Reply<Vec<TcgRow>>),
    /// A TCG+ copy merged into a hand-made event (item 49's menu): the hand-made event's id.
    MergeCopy(i64, i64, Reply<i64>),
    /// The Upcoming tab: the stores to search around and the events TCG+ lists near the chosen one.
    Upcoming(Reply<UpcomingView>),
    /// A stored TCG+ event refreshed.
    Refresh(i64, Reply<()>),
    /// The unimported events are queued (after a listing) and run in the background.
    RunAll,
    /// The queue run on from a stop.
    Resume,
    /// A live check of a stored event: what is new.
    Live(i64, Reply<Vec<LiveUpdate>>),
    /// The questions before entering an event (the entry panel).
    Questionnaire(i64, Reply<EntryForm>),
    /// An entry in an event with the player's answers (sent once).
    Enter(i64, Vec<FormAnswer>, Reply<EntryAnswer>),
    /// A withdrawal from an event (sent once).
    Withdraw(i64, Reply<WithdrawAnswer>),
}

/// The owner's state: the store, the settings, the screens' link, the client and importer when built, and the jobs in
/// progress (a listing being read, an import-all run going on).
pub struct Owner {
    pub(super) store: SharedStore,
    pub(super) settings: Rc<dyn SettingsStore>,
    pub(super) link: Link,
    wiring: Wiring,
    client: Option<TcgPlus>,
    pub(super) importer: Option<Importer<Vault, PrefsQueue>>,
    /// The listing being read, when one is.
    pub(super) listing: Option<Listed>,
    /// Whether an import-all run is going on (its steps are taken between the other work).
    pub(super) running: bool,
    /// Which background unit is next when a listing and a run both wait: they take turns.
    pub(super) listing_turn: bool,
    /// The events as they stood before the last link or merge, for its undo.
    pub(super) undo: Option<Vec<EventSnapshot>>,
    /// Whether an entry or a withdrawal was sent since the kept entered events were read: they are read again before
    /// the Upcoming tab says who is entered.
    pub(super) entered_stale: bool,
}

/// Runs the owner until the screens are gone. Commands that have arrived are served first; then one unit of background
/// work; when there is none, the next command is awaited.
pub async fn run(mut owner: Owner, mut commands: UnboundedReceiver<Command>) {
    sets::backfill_at_start(&owner.store);
    owner.carry_on();
    loop {
        if owner.busy() {
            match commands.try_recv() {
                Ok(command) => owner.handle(command).await,
                Err(error) if error.is_closed() => break,
                Err(_) => owner.work().await,
            }
        } else {
            match commands.next().await {
                Some(command) => owner.handle(command).await,
                None => break,
            }
        }
    }
}

impl Owner {
    /// An owner with no client yet (built at the first call, from the saved sign-in), calling the address and keeping
    /// the sign-in where `wiring` says.
    #[must_use]
    pub fn new(store: SharedStore, settings: Rc<dyn SettingsStore>, link: Link, wiring: Wiring) -> Self {
        Self {
            store,
            settings,
            link,
            wiring,
            client: None,
            importer: None,
            listing: None,
            running: false,
            listing_turn: false,
            undo: None,
            entered_stale: false,
        }
    }

    /// Whether a sign-in is saved.
    pub(super) fn signed_in(&self) -> bool {
        TokenVault::load(&self.wiring.vault).is_some()
    }

    /// Whether a listing or a run is going on, so the owner has background work to do.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.listing.is_some() || self.running
    }

    pub(super) async fn handle(&mut self, command: Command) {
        match command {
            Command::Reconnect => self.drop_client(),
            Command::SignedOut => self.signed_out().await,
            Command::Account(reply) => {
                let result = self.account().await;
                answer(reply, self.settle(result));
            }
            Command::Listing(reply) => answer(reply, self.settle_kept(self.kept_view())),
            Command::RefreshListing(reply) => {
                let result = self.refresh_kept().await;
                answer(reply, self.settle(result));
            }
            Command::OlderListing(reply) => {
                let result = self.older_kept().await;
                answer(reply, self.settle(result));
            }
            Command::ImportOne(id, reply) => {
                self.link.reporter.importing(Some(id));
                let result = self.import_one(id).await.map(owner_merge::screen_answer);
                self.link.reporter.importing(None);
                answer(reply, self.settle(result));
            }
            Command::Refresh(id, reply) => {
                let result = self.refresh(id).await;
                answer(reply, self.settle(result));
            }
            Command::RunAll => self.run_all(),
            Command::Resume => self.resume(),
            Command::Live(id, reply) => {
                let result = self.live(id).await;
                answer(reply, self.settle(result));
            }
            Command::Upcoming(reply) => self.answer_upcoming(reply).await,
            other => self.handle_more(other).await,
        }
    }

    fn drop_client(&mut self) {
        if self.running {
            // the run goes with its importer: left on Running, the screen would offer only a Cancel that reaches nobody
            self.link.reporter.progress(RunView::idle());
        }
        self.client = None;
        self.importer = None;
        self.running = false;
    }

    /// Forgets the sign-in again when a renewal that was under way as the person signed out saved it back. A newer
    /// sign-in is another token, and stays.
    fn forget_renewed(&self) {
        let Some(client) = &self.client else {
            return;
        };
        if TokenVault::load(&self.wiring.vault).is_some_and(|saved| saved == client.token())
            && let Err(why) = self.wiring.vault.forget()
        {
            tracing::error!(%why, "the renewed TCG+ sign-in could not be forgotten");
        }
    }

    /// The sign-in was forgotten: the queue, the cached account and any listing go too (the importer's queue is in its
    /// memory until dropped, so the client goes with them).
    async fn signed_out(&mut self) {
        self.forget_renewed();
        self.drop_client();
        self.entered_stale = false;
        if self.listing.take().is_some() {
            // the bar was counting the pages being read
            self.link.reporter.progress(RunView::idle());
        }
        if let Err(why) = self.forget_kept().await {
            tracing::error!(?why, "the TCG+ kept list was not forgotten");
        }
        for key in [
            timtapper_prefs::TCG_PLUS_QUEUE,
            timtapper_prefs::TCG_PLUS_RUN_GOING,
            timtapper_prefs::TCG_PLUS_NAME,
            timtapper_prefs::TCG_PLUS_MEMBER,
        ] {
            if let Err(why) = self.settings.set(key, "") {
                tracing::error!(%why, key, "TCG+ setting not cleared");
            }
        }
    }

    /// Reads a signed-in call's answer: a success clears the expiry flag; a refusal reads as its reason, and an expired sign-in sets it.
    pub(super) fn settle<T>(&self, result: Result<T, ImportError>) -> Result<T, ImportReason> {
        match result {
            Ok(value) => {
                self.link.reporter.clear_expired();
                Ok(value)
            }
            Err(error) => Err(self.reason_of(&error)),
        }
    }

    /// Reads an answer that needed no signed-in call: a success says nothing about the sign-in, so the expiry flag stays.
    pub(super) fn settle_kept<T>(&self, result: Result<T, ImportError>) -> Result<T, ImportReason> {
        result.map_err(|error| self.reason_of(&error))
    }

    /// The reason an error stops at for the screens (an expired sign-in sets the flag).
    pub(super) fn reason_of(&self, error: &ImportError) -> ImportReason {
        let reason = error.reason();
        if reason == ImportReason::SignedOut {
            self.link.reporter.expired();
        }
        reason
    }

    /// The client for the saved sign-in, built on first use.
    fn connect_client(&mut self) -> Result<TcgPlus, ImportError> {
        if let Some(client) = &self.client {
            return Ok(client.clone());
        }
        let client = connect(&self.wiring.vault, &(self.wiring.base)(), None)?.with_pause(self.wiring.pause);
        self.client = Some(client.clone());
        Ok(client)
    }

    /// The importer, built on first use (its queue loads from the settings now).
    pub(super) fn importer(&mut self) -> Result<&mut Importer<Vault, PrefsQueue>, ImportError> {
        if self.importer.is_none() {
            let client = self.connect_client()?;
            let importer = Importer::new(
                client,
                self.wiring.vault.clone(),
                PrefsQueue::new(Rc::clone(&self.settings)),
            )
            .with_leaders(known_leader(self.store.clone()))
            .with_sets(sets::set_on_day(self.store.clone()))
            .on_progress(report(self.link.clone()));
            *self.link.canceller.borrow_mut() = Some(importer.canceller());
            self.importer = Some(importer);
        }
        self.importer
            .as_mut()
            .ok_or(ImportError::Keep("the importer could not be built".into()))
    }

    async fn account(&mut self) -> Result<Account, ImportError> {
        let profile = self.importer()?.profile().await?;
        let account = Account {
            name: profile.player_name,
            member: profile.membership_number,
        };
        cache_account(self.settings.as_ref(), &account);
        Ok(account)
    }

    async fn import_one(&mut self, id: i64) -> Result<timtapper_tcg_importer::ImportAnswer, ImportError> {
        let store = self.store.clone();
        let answer = self.importer()?.import_asking(&store, id).await?;
        if matches!(answer, timtapper_tcg_importer::ImportAnswer::Stored(_)) {
            self.importer()?.check_done(id)?;
        }
        Ok(answer)
    }

    async fn refresh(&mut self, event_id: i64) -> Result<(), ImportError> {
        let store = self.store.clone();
        self.importer()?.refresh(&store, event_id).await?;
        Ok(())
    }

    /// Resumes the queue from its stop (the importer clears TCG+'s block first). Ignored while a run is going on.
    fn resume(&mut self) {
        if self.running {
            return;
        }
        if let Err(error) = self.importer().map(|importer| importer.clear_block()) {
            return self.fail_run(&error);
        }
        self.start_run();
    }

    /// Begins the run over the queue: its counts are shown, and its steps are taken between the other work.
    pub(super) fn start_run(&mut self) {
        if let Err(error) = self.importer().map(timtapper_tcg_importer::Importer::begin_run) {
            return self.fail_run(&error);
        }
        self.running = true;
        self.note_going(RunGoing::Yes);
    }

    /// A run that couldn't start (or couldn't queue) stops at once; an expired sign-in sets the flag.
    pub(super) fn fail_run(&mut self, error: &ImportError) {
        let reason = self.reason_of(error);
        self.show_stop(reason);
    }

    pub(super) fn show_stop(&mut self, reason: ImportReason) {
        tracing::warn!(?reason, "TCG+ import run stopped before it started");
        self.note_going(RunGoing::after(reason));
        self.link.reporter.progress(RunView {
            phase: RunPhase::Stopped(reason),
            ..RunView::idle()
        });
    }

    /// One live check: refreshes a running event and says what is new (the end, or a round paired since the last
    /// check).
    async fn live(&mut self, event_id: i64) -> Result<Vec<LiveUpdate>, ImportError> {
        let store = self.store.clone();
        self.importer()?.refresh(&store, event_id).await?;
        let event = rows::event_of(&store, event_id).map_err(ImportError::Store)?;
        let Some(tcg_id) = event.tcg_plus_event_id else {
            return Ok(Vec::new());
        };
        // TCG+ has published the final results: the event is over, so there is nothing left to follow
        if event.finished && event.placement.is_none() {
            return Ok(Vec::new());
        }
        let seen = live::read(self.settings.as_ref(), event_id);
        if let Some(place) = event.placement {
            return Ok(live::ended(
                self.settings.as_ref(),
                event_id,
                seen,
                (place, event.players),
            ));
        }
        let pairing = self.connect_client()?.pairing(tcg_id).await?;
        Ok(live::paired(self.settings.as_ref(), event_id, seen, &pairing))
    }
}

/// Sends an answer; a screen that left before it is logged (the answer has nowhere to go).
pub(super) fn answer<T>(reply: Reply<T>, result: Result<T, ImportReason>) {
    if reply.send(result).is_err() {
        tracing::info!("a TCG+ answer's screen had left");
    }
}
