/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.462459
+ Revised: 	2026/12/27 06:08:09.415469
*/

//! The app's [`TcgPlusPort`]: the sign-in (its window, then the secret store), and every other request sent to the owner
//! task, each answered when the owner has it.

use std::{rc::Rc, time::Duration};

use dioxus::prelude::*;
use futures_channel::{mpsc::UnboundedSender, oneshot};
use timtapper_i18n::Lang;
use timtapper_platform_notify as notify;
use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, ImportReason, WithdrawAnswer};
use timtapper_ui_shared::{LocalFuture, SettingsStore};
use timtapper_ui_tcg_plus::{
    Account, ImportAnswer, ListingView, LiveNotices, LiveUpdate, RememberEmail, RunView, TcgPlusPort, TcgRow,
    UpcomingView, WorkNote,
};

use super::email::RememberedEmail;
use super::link::{Link, Signals};
use super::owner::{Command, Reply};
use super::sign_in::sign_in_window;
use super::vault::Vault;

/// What the port is built from: the owner's channel, the settings, the owner's link, the sign-in's store and the signals
/// the screens read.
pub struct PortParts {
    /// The owner's channel.
    pub commands: UnboundedSender<Command>,
    /// The settings the account and the live notices are kept in.
    pub settings: Rc<dyn SettingsStore>,
    /// The owner's link (its canceller and reporter).
    pub link: Link,
    /// The sign-in's secret store.
    pub vault: Vault,
    /// The remembered e-mail (kept only when the person chose to remember it).
    pub email: RememberedEmail,
    /// The signals the screens read.
    pub signals: Signals,
}

/// The port the screens use: it sends commands to the owner and keeps the sign-in's state.
pub struct AppTcgPlus {
    commands: UnboundedSender<Command>,
    settings: Rc<dyn SettingsStore>,
    link: Link,
    vault: Vault,
    email: RememberedEmail,
    signals: Signals,
}

impl AppTcgPlus {
    /// A port built from its parts.
    #[must_use]
    pub fn new(parts: PortParts) -> Self {
        Self {
            commands: parts.commands,
            settings: parts.settings,
            link: parts.link,
            vault: parts.vault,
            email: parts.email,
            signals: parts.signals,
        }
    }

    /// Sends a command that needs no answer; a refusal (the owner has stopped) is logged.
    fn send(&self, command: Command) {
        if self.commands.unbounded_send(command).is_err() {
            tracing::error!("the TCG+ owner has stopped: a request was dropped");
        }
    }

    /// Sends a command and waits for its answer (a lost answer reads as `Other`).
    fn ask<T: 'static>(&self, make: impl FnOnce(Reply<T>) -> Command) -> LocalFuture<Result<T, ImportReason>> {
        let (reply, answer) = oneshot::channel();
        let sent = self.commands.unbounded_send(make(reply)).is_ok();
        Box::pin(async move {
            if !sent {
                tracing::error!("the TCG+ owner has stopped: a request was dropped");
                return Err(ImportReason::Other);
            }
            answer.await.unwrap_or(Err(ImportReason::Other))
        })
    }

    /// The remember choice as the setting holds it.
    fn remember_choice(&self) -> RememberEmail {
        if self.remember_email() {
            RememberEmail::On
        } else {
            RememberEmail::Off
        }
    }

    /// A setting's text, empty when unset.
    fn setting(&self, key: &str) -> Option<String> {
        self.settings.get(key).filter(|text| !text.is_empty())
    }

    /// Saves a setting; a write that fails is logged, the screen keeps what it shows.
    fn save(&self, key: &str, value: &str) {
        if let Err(why) = self.settings.set(key, value) {
            tracing::error!(%why, "a TCG+ setting was not kept");
        }
    }
}

impl TcgPlusPort for AppTcgPlus {
    fn signed_in(&self) -> bool {
        self.vault.signed_in()
    }

    fn account(&self) -> Option<Account> {
        if !self.signed_in() {
            return None;
        }
        Some(Account {
            name: self.setting(timtapper_prefs::TCG_PLUS_NAME),
            member: self.setting(timtapper_prefs::TCG_PLUS_MEMBER),
        })
    }

    fn expired(&self) -> Signal<bool> {
        self.signals.expired
    }

    fn live_notices(&self) -> bool {
        self.settings.get(timtapper_prefs::TCG_PLUS_LIVE_NOTICES).as_deref() != Some("false")
    }

    fn set_live_notices(&self, notices: LiveNotices) {
        let value = match notices {
            LiveNotices::On => "true",
            LiveNotices::Off => "false",
        };
        if let Err(why) = self.settings.set(timtapper_prefs::TCG_PLUS_LIVE_NOTICES, value) {
            tracing::error!(%why, "the live notices setting was not kept");
        }
        if notices == LiveNotices::On {
            let access = notify::access();
            tracing::info!(?access, "live notices are on; the notification access is checked");
            if access == notify::Access::Ask {
                ask_notice_permission();
            }
        }
    }

    fn system_notice(&self, channel: &str, title: &str, text: &str) {
        if let Err(why) = notify::notify(channel, title, text) {
            tracing::error!(%why, "the live notice was not shown as a system notification");
        }
    }

    fn on_screen(&self) -> Option<bool> {
        notify::on_screen()
    }

    fn system_notices_blocked(&self) -> bool {
        notify::access() != notify::Access::Allowed
    }

    fn remember_email(&self) -> bool {
        self.settings.get(timtapper_prefs::TCG_PLUS_REMEMBER_EMAIL).as_deref() == Some("true")
    }

    fn set_remember_email(&self, choice: RememberEmail) {
        let value = match choice {
            RememberEmail::On => "true",
            RememberEmail::Off => "false",
        };
        if let Err(why) = self.settings.set(timtapper_prefs::TCG_PLUS_REMEMBER_EMAIL, value) {
            tracing::error!(%why, "the remember-e-mail setting was not kept");
        }
        self.email.apply(choice);
    }

    fn sign_in(&self, lang: Lang) -> LocalFuture<Result<(), String>> {
        let commands = self.commands.clone();
        let link = self.link.clone();
        let vault = self.vault.clone();
        let email = self.email.clone();
        let choice = self.remember_choice();
        let remembered = if choice == RememberEmail::On {
            email.remembered()
        } else {
            None
        };
        Box::pin(async move {
            let tr = |english: &str| lang.translate(english);
            let session = sign_in_window(lang, remembered).await?;
            if let Err(why) = vault.keep(session.token.as_str()) {
                tracing::error!(%why, "the TCG+ sign-in could not be kept");
                return Err(tr("Could not keep your TCG+ sign-in on this device."));
            }
            email.after_sign_in(session.email.clone(), choice);
            link.reporter.clear_expired();
            if commands.unbounded_send(Command::Reconnect).is_err() {
                tracing::error!("the TCG+ owner has stopped: the sign-in was not taken up");
            }
            // the account is read now, so the section shows it and the cache holds it offline
            let (reply, answer) = oneshot::channel();
            if commands.unbounded_send(Command::Account(reply)).is_ok() {
                // a failure is logged by the owner and the section shows what is cached
                drop(answer.await);
            }
            Ok(())
        })
    }

    fn sign_out(&self) {
        if let Some(canceller) = self.link.canceller.borrow().as_ref() {
            canceller.cancel();
        }
        if let Err(why) = self.vault.forget() {
            tracing::error!(%why, "the TCG+ sign-in could not be forgotten");
        }
        self.email.forget();
        self.link.reporter.clear_expired();
        self.send(Command::SignedOut);
    }

    fn refresh_account(&self) -> LocalFuture<Result<Account, ImportReason>> {
        self.ask(Command::Account)
    }

    fn listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        self.ask(Command::Listing)
    }

    fn refresh_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        self.ask(Command::RefreshListing)
    }

    fn older_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        self.ask(Command::OlderListing)
    }

    fn upcoming(&self) -> LocalFuture<Result<UpcomingView, ImportReason>> {
        self.ask(Command::Upcoming)
    }

    fn questionnaire(&self, event: i64) -> LocalFuture<Result<EntryForm, ImportReason>> {
        self.ask(|reply| Command::Questionnaire(event, reply))
    }

    fn enter(&self, event: i64, answers: Vec<FormAnswer>) -> LocalFuture<Result<EntryAnswer, ImportReason>> {
        self.ask(|reply| Command::Enter(event, answers, reply))
    }

    fn withdraw(&self, event: i64) -> LocalFuture<Result<WithdrawAnswer, ImportReason>> {
        self.ask(|reply| Command::Withdraw(event, reply))
    }

    fn choose_upcoming_store(&self, store: String) {
        self.save(timtapper_prefs::TCG_PLUS_UPCOMING_STORE, &store);
    }

    fn choose_upcoming_km(&self, km: u32) {
        self.save(timtapper_prefs::TCG_PLUS_UPCOMING_KM, &km.to_string());
    }

    fn saved_tab(&self) -> String {
        self.setting(timtapper_prefs::TCG_PLUS_TAB)
            .unwrap_or_else(|| timtapper_ui_tcg_plus::MINE.to_owned())
    }

    fn save_tab(&self, tab: &str) {
        self.save(timtapper_prefs::TCG_PLUS_TAB, tab);
    }

    fn import_one(&self, tcg_id: i64) -> LocalFuture<Result<ImportAnswer, ImportReason>> {
        self.ask(|reply| Command::ImportOne(tcg_id, reply))
    }

    fn link(&self, tcg_id: i64, event_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        self.ask(|reply| Command::Link(tcg_id, event_id, reply))
    }

    fn keep_both(&self, tcg_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        self.ask(|reply| Command::KeepBoth(tcg_id, reply))
    }

    fn undo_link(&self) -> LocalFuture<Result<(), ImportReason>> {
        self.ask(Command::UndoLink)
    }

    fn entered_today(&self) -> LocalFuture<Result<Vec<TcgRow>, ImportReason>> {
        self.ask(Command::Entered)
    }

    fn merge_copy(&self, imported_id: i64, event_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        self.ask(|reply| Command::MergeCopy(imported_id, event_id, reply))
    }

    fn refresh(&self, event_id: i64) -> LocalFuture<Result<(), ImportReason>> {
        self.ask(|reply| Command::Refresh(event_id, reply))
    }

    fn start_run(&self) {
        // the import goes on out of sight with a notification, which Android 13 and later show only when allowed
        if notify::access() == notify::Access::Ask {
            ask_notice_permission();
        }
        self.send(Command::RunAll);
    }

    fn carry_on_run(&self) {
        self.send(Command::RunAll);
    }

    fn resume(&self) {
        self.send(Command::Resume);
    }

    fn cancel(&self) {
        // at once: the run itself ends only after its event, and the app may be closed before that
        self.save(timtapper_prefs::TCG_PLUS_RUN_GOING, "");
        if let Some(canceller) = self.link.canceller.borrow().as_ref() {
            canceller.cancel();
        }
    }

    fn importing(&self) -> Signal<Option<i64>> {
        self.signals.importing
    }

    fn run_view(&self) -> Signal<RunView> {
        self.signals.progress
    }

    fn live_check(&self, event_id: i64) -> LocalFuture<Result<Vec<LiveUpdate>, ImportReason>> {
        self.ask(|reply| Command::Live(event_id, reply))
    }

    fn keep_running(&self, work: Option<&WorkNote>) {
        let work = work.map(|note| notify::Work {
            channel: note.channel.clone(),
            text: note.text.clone(),
            paused: note.paused.clone(),
        });
        if let Err(why) = notify::keep_running(work.as_ref()) {
            tracing::error!(%why, "the app could not be kept running out of sight");
        }
    }

    fn reading_since(&self) -> i64 {
        let noted = self.setting(timtapper_prefs::TCG_PLUS_READING_SINCE);
        noted.and_then(|text| text.parse().ok()).unwrap_or_else(|| {
            let now = timtapper_clock::now_unix();
            self.save(timtapper_prefs::TCG_PLUS_READING_SINCE, &now.to_string());
            now
        })
    }

    fn wait(&self, duration: Duration) -> LocalFuture<()> {
        Box::pin(wait(duration))
    }
}

/// Waits for `duration` on a timer thread (the app's threads, not the UI's). A timer that can't start ends the wait
/// for good rather than spinning the live check.
async fn wait(duration: Duration) {
    let (done, waited) = oneshot::channel::<()>();
    let started = std::thread::Builder::new()
        .name("tcg-plus-live-wait".to_owned())
        .spawn(move || {
            std::thread::sleep(duration);
            if done.send(()).is_err() {
                tracing::debug!("the TCG+ live wait's screen had left");
            }
        });
    match started {
        Ok(_) => drop(waited.await),
        Err(why) => {
            tracing::error!(%why, "no timer for the TCG+ live check: it stops");
            std::future::pending::<()>().await;
        }
    }
}

/// Asks the system for the notification permission (Android 13 and later): the notices were turned on, an event is
/// followed, or an Import all starts.
fn ask_notice_permission() {
    if let Err(why) = notify::request_permission() {
        tracing::error!(%why, "the notification permission was not asked for");
    }
}
