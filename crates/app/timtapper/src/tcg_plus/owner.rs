/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.232856
+ Revised: 	2026/12/22 18:26:24.449570
*/

//! The one owner of the TCG+ client, the importer and the run: every command the screens send is handled here, one at
//! a time, so the importer (which takes `&mut self`) and its pacer are never shared across tasks. A run takes as long
//! as its queue; commands wait behind it (cancel is a flag, so it is never waited for).

use std::rc::Rc;

use futures_channel::{mpsc::UnboundedReceiver, oneshot};
use futures_util::StreamExt;
use timtapper_catalog::LeaderStore;
use timtapper_storage::SharedStore;
use timtapper_tcg_import::ImportReason;
use timtapper_tcg_importer::{ImportError, Importer, Progress, RunState, connect};
use timtapper_tcg_plus::TcgPlus;
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_tcg_plus::{Account, LiveUpdate, RunPhase, RunView, TcgRow};

use super::link::Link;
use super::live;
use super::queue::PrefsQueue;
use super::rows;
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
    /// The player's events.
    Listing(Reply<Vec<TcgRow>>),
    /// One event imported (or refreshed when stored): the stored event's id.
    ImportOne(i64, Reply<i64>),
    /// A stored TCG+ event refreshed.
    Refresh(i64, Reply<()>),
    /// The queue of unimported events, run in the background.
    RunAll,
    /// The queue run on from a stop.
    Resume,
    /// A live check of a stored event: what is new.
    Live(i64, Reply<Vec<LiveUpdate>>),
}

/// The owner's state: the store, the settings, the screens' link, and the client and importer when built.
pub struct Owner {
    store: SharedStore,
    settings: Rc<dyn SettingsStore>,
    link: Link,
    wiring: Wiring,
    client: Option<TcgPlus>,
    importer: Option<Importer<Vault, PrefsQueue>>,
}

/// Runs the owner until the screens are gone.
pub async fn run(mut owner: Owner, mut commands: UnboundedReceiver<Command>) {
    while let Some(command) = commands.next().await {
        owner.handle(command).await;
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
        }
    }

    pub(super) async fn handle(&mut self, command: Command) {
        match command {
            Command::Reconnect => self.drop_client(),
            Command::SignedOut => self.signed_out(),
            Command::Account(reply) => {
                let result = self.account().await;
                answer(reply, self.settle(result));
            }
            Command::Listing(reply) => {
                let result = self.listing().await;
                answer(reply, self.settle(result));
            }
            Command::ImportOne(id, reply) => {
                let result = self.import_one(id).await;
                answer(reply, self.settle(result));
            }
            Command::Refresh(id, reply) => {
                let result = self.refresh(id).await;
                answer(reply, self.settle(result));
            }
            Command::RunAll => self.run_all().await,
            Command::Resume => self.resume().await,
            Command::Live(id, reply) => {
                let result = self.live(id).await;
                answer(reply, self.settle(result));
            }
        }
    }

    fn drop_client(&mut self) {
        self.client = None;
        self.importer = None;
    }

    /// The sign-in was forgotten: the queue and the cached account go too (the importer's queue is in its memory until
    /// dropped, so the client goes with them).
    fn signed_out(&mut self) {
        self.drop_client();
        for key in [
            timtapper_prefs::TCG_PLUS_QUEUE,
            timtapper_prefs::TCG_PLUS_NAME,
            timtapper_prefs::TCG_PLUS_MEMBER,
        ] {
            if let Err(why) = self.settings.set(key, "") {
                tracing::error!(%why, key, "TCG+ setting not cleared");
            }
        }
    }

    /// Reads an answer: a success clears the expiry flag; a refusal reads as its reason, and an expired sign-in sets it.
    fn settle<T>(&self, result: Result<T, ImportError>) -> Result<T, ImportReason> {
        match result {
            Ok(value) => {
                self.link.reporter.clear_expired();
                Ok(value)
            }
            Err(error) => {
                let reason = error.reason();
                if reason == ImportReason::SignedOut {
                    self.link.reporter.expired();
                }
                Err(reason)
            }
        }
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
    fn importer(&mut self) -> Result<&mut Importer<Vault, PrefsQueue>, ImportError> {
        if self.importer.is_none() {
            let client = self.connect_client()?;
            let importer = Importer::new(
                client,
                self.wiring.vault.clone(),
                PrefsQueue::new(Rc::clone(&self.settings)),
            )
            .with_leaders(known_leader(self.store.clone()))
            .on_progress(report(self.link.clone()));
            *self.link.canceller.borrow_mut() = Some(importer.canceller());
            self.importer = Some(importer);
        }
        self.importer
            .as_mut()
            .ok_or(ImportError::Keep("the importer could not be built".into()))
    }

    async fn account(&mut self) -> Result<Account, ImportError> {
        let profile = self.connect_client()?.profile().await?;
        let account = Account {
            name: profile.player_name,
            member: profile.membership_number,
        };
        cache_account(self.settings.as_ref(), &account);
        Ok(account)
    }

    async fn listing(&mut self) -> Result<Vec<TcgRow>, ImportError> {
        let store = self.store.clone();
        let listed = self.importer()?.listing(&store).await?;
        let stored = rows::stored_ids(&store).map_err(ImportError::Store)?;
        let mut titles = self.link.titles.borrow_mut();
        titles.clear();
        for event in &listed {
            titles.insert(event.id, rows::title_of(event));
        }
        Ok(rows::rows(&listed, &stored))
    }

    async fn import_one(&mut self, id: i64) -> Result<i64, ImportError> {
        let store = self.store.clone();
        Ok(self.importer()?.import_one(&store, id).await?.event_id)
    }

    async fn refresh(&mut self, event_id: i64) -> Result<(), ImportError> {
        let store = self.store.clone();
        self.importer()?.refresh(&store, event_id).await?;
        Ok(())
    }

    /// Queues and runs the unimported events; a failure before the run (the list, the queue) stops it at once.
    async fn run_all(&mut self) {
        let store = self.store.clone();
        let outcome = match self.importer() {
            Ok(importer) => importer.import_all(&store).await,
            Err(error) => Err(error),
        };
        if let Err(error) = outcome {
            self.fail_run(error);
        }
    }

    /// Resumes the queue from its stop (the importer clears TCG+'s block first).
    async fn resume(&mut self) {
        let store = self.store.clone();
        if let Err(error) = self.importer().map(|_| ()) {
            return self.fail_run(error);
        }
        if let Some(importer) = self.importer.as_mut() {
            importer.resume(&store).await;
        }
    }

    /// A run that couldn't start (or couldn't queue) stops at once; an expired sign-in sets the flag.
    fn fail_run(&mut self, error: ImportError) {
        let reason = match self.settle::<()>(Err(error)) {
            Err(reason) => reason,
            Ok(()) => ImportReason::Other,
        };
        self.show_stop(reason);
    }

    fn show_stop(&mut self, reason: ImportReason) {
        tracing::warn!(?reason, "TCG+ import run stopped before it started");
        self.link.reporter.progress(RunView {
            phase: RunPhase::Stopped(reason),
            ..RunView::idle()
        });
    }

    /// One live check: refreshes a running event and says what is new (the end, or a round paired since the last check).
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
fn answer<T>(reply: Reply<T>, result: Result<T, ImportReason>) {
    if reply.send(result).is_err() {
        tracing::info!("a TCG+ answer's screen had left");
    }
}

/// Keeps the account for showing offline (a failure is logged, the account shows as it was).
fn cache_account(settings: &dyn SettingsStore, account: &Account) {
    let name = account.name.clone().unwrap_or_default();
    let member = account.member.clone().unwrap_or_default();
    for (key, value) in [
        (timtapper_prefs::TCG_PLUS_NAME, name),
        (timtapper_prefs::TCG_PLUS_MEMBER, member),
    ] {
        if let Err(why) = settings.set(key, &value) {
            tracing::error!(%why, key, "TCG+ account not cached");
        }
    }
}

/// Whether a card code is a leader in the catalogue (a store that can't be read says no, and logs it).
fn known_leader(store: SharedStore) -> impl Fn(&str) -> bool + 'static {
    move |code: &str| {
        store
            .leaders()
            .inspect_err(|error| tracing::error!(%error, "the leader catalogue couldn't be read"))
            .is_ok_and(|leaders| leaders.iter().any(|leader| leader.code == code))
    }
}

/// The importer's progress, as the run view the screens read (titles from the listing when it is known).
fn report(link: Link) -> impl Fn(&Progress) + 'static {
    move |progress: &Progress| {
        let titles = link.titles.borrow();
        let view = RunView {
            phase: phase_of(progress.state),
            total: progress.total,
            done: progress.done,
            skipped: progress.skipped,
            current: progress.current.and_then(|id| titles.get(&id).cloned()),
        };
        link.reporter.progress(view);
    }
}

fn phase_of(state: RunState) -> RunPhase {
    match state {
        RunState::Idle => RunPhase::Idle,
        RunState::Running => RunPhase::Running,
        RunState::Stopped(reason) => RunPhase::Stopped(reason),
        RunState::Cancelled => RunPhase::Cancelled,
        RunState::Finished => RunPhase::Finished,
    }
}
