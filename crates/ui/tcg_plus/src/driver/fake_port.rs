/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:25:38.312220
+ Revised: 	2026/12/27 06:08:11.045825
*/

//! The follower's fake clock and fake port: the port answers from queues (an empty queue answers the quiet default)
//! and records what the follower asked. The methods the follower never calls say so when they are called.

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    time::Duration,
};

use dioxus::prelude::*;
use timtapper_i18n::Lang;
use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, ImportReason, WithdrawAnswer};
use timtapper_ui_shared::LocalFuture;

use super::Clock;
use crate::keep_running::WorkNote;
use crate::port::{
    Account, ImportAnswer, ListingView, LiveNotices, LiveUpdate, RememberEmail, RunView, TcgPlusPort, TcgRow,
};
use crate::upcoming::UpcomingView;

/// A clock the test moves by hand.
pub(super) struct FakeClock {
    pub(super) now: Cell<i64>,
}

impl Clock for Rc<FakeClock> {
    fn now(&self) -> i64 {
        self.now.get()
    }

    fn today(&self) -> String {
        "2026-12-23".to_owned()
    }

    fn wall(&self) -> i64 {
        self.now.get()
    }
}

/// A port that answers from queues (an empty queue answers the quiet default) and records what it was asked.
pub(super) struct FakePort {
    pub(super) clock: Rc<FakeClock>,
    pub(super) signed: Cell<bool>,
    /// TCG+ said the sign-in has expired.
    pub(super) expired: Cell<bool>,
    pub(super) notices: Cell<bool>,
    pub(super) set_calls: Cell<u32>,
    pub(super) entered: RefCell<VecDeque<Result<Vec<TcgRow>, ImportReason>>>,
    pub(super) entered_at: RefCell<Vec<i64>>,
    pub(super) imports: RefCell<VecDeque<Result<ImportAnswer, ImportReason>>>,
    pub(super) import_calls: RefCell<Vec<i64>>,
    pub(super) live: RefCell<VecDeque<Result<Vec<LiveUpdate>, ImportReason>>>,
    pub(super) live_at: RefCell<Vec<(i64, i64)>>,
    pub(super) system: RefCell<Vec<String>>,
    pub(super) reads: RefCell<VecDeque<Result<(), ImportReason>>>,
    pub(super) read_at: RefCell<Vec<(i64, i64)>>,
}

impl FakePort {
    pub(super) fn new(clock: Rc<FakeClock>) -> Self {
        Self {
            clock,
            signed: Cell::new(true),
            expired: Cell::new(false),
            notices: Cell::new(false),
            set_calls: Cell::new(0),
            entered: RefCell::default(),
            entered_at: RefCell::default(),
            imports: RefCell::default(),
            import_calls: RefCell::default(),
            live: RefCell::default(),
            live_at: RefCell::default(),
            system: RefCell::default(),
            reads: RefCell::default(),
            read_at: RefCell::default(),
        }
    }
}

/// The port methods the follower never calls: asking for one is a bug in the test.
pub(super) fn not_called<T>() -> T {
    unreachable!("the follower doesn't call this")
}

impl TcgPlusPort for FakePort {
    fn signed_in(&self) -> bool {
        self.signed.get()
    }

    fn account(&self) -> Option<Account> {
        not_called()
    }

    fn expired(&self) -> Signal<bool> {
        not_called()
    }

    fn usable(&self) -> bool {
        self.signed.get() && !self.expired.get()
    }

    fn live_notices(&self) -> bool {
        self.notices.get()
    }

    fn set_live_notices(&self, notices: LiveNotices) {
        self.set_calls.set(self.set_calls.get() + 1);
        self.notices.set(notices == LiveNotices::On);
    }

    fn system_notice(&self, channel: &str, _title: &str, _text: &str) {
        self.system.borrow_mut().push(channel.to_owned());
    }

    fn on_screen(&self) -> Option<bool> {
        not_called()
    }

    fn system_notices_blocked(&self) -> bool {
        not_called()
    }

    fn remember_email(&self) -> bool {
        not_called()
    }

    fn set_remember_email(&self, _choice: RememberEmail) {
        not_called::<()>();
    }

    fn sign_in(&self, _lang: Lang) -> LocalFuture<Result<(), String>> {
        not_called()
    }

    fn sign_out(&self) {
        not_called::<()>();
    }

    fn refresh_account(&self) -> LocalFuture<Result<Account, ImportReason>> {
        not_called()
    }

    fn listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        not_called()
    }

    fn refresh_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        not_called()
    }

    fn older_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        not_called()
    }

    fn import_one(&self, tcg_id: i64) -> LocalFuture<Result<ImportAnswer, ImportReason>> {
        self.import_calls.borrow_mut().push(tcg_id);
        let answer = self
            .imports
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(ImportAnswer::Stored(1)));
        Box::pin(async move { answer })
    }

    fn upcoming(&self) -> LocalFuture<Result<UpcomingView, ImportReason>> {
        not_called()
    }

    fn choose_upcoming_store(&self, _store: String) {
        not_called::<()>();
    }

    fn choose_upcoming_km(&self, _km: u32) {
        not_called::<()>();
    }

    fn saved_tab(&self) -> String {
        not_called()
    }

    fn save_tab(&self, _tab: &str) {
        not_called::<()>();
    }

    fn questionnaire(&self, _event: i64) -> LocalFuture<Result<EntryForm, ImportReason>> {
        not_called()
    }

    fn enter(&self, _event: i64, _answers: Vec<FormAnswer>) -> LocalFuture<Result<EntryAnswer, ImportReason>> {
        not_called()
    }

    fn withdraw(&self, _event: i64) -> LocalFuture<Result<WithdrawAnswer, ImportReason>> {
        not_called()
    }

    fn link(&self, _tcg_id: i64, _event_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        not_called()
    }

    fn keep_both(&self, _tcg_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        not_called()
    }

    fn undo_link(&self) -> LocalFuture<Result<(), ImportReason>> {
        not_called()
    }

    fn entered_today(&self) -> LocalFuture<Result<Vec<TcgRow>, ImportReason>> {
        self.entered_at.borrow_mut().push(self.clock.now());
        let answer = self.entered.borrow_mut().pop_front().unwrap_or(Ok(Vec::new()));
        Box::pin(async move { answer })
    }

    fn merge_copy(&self, _imported_id: i64, _event_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        not_called()
    }

    fn refresh(&self, event_id: i64) -> LocalFuture<Result<(), ImportReason>> {
        self.read_at.borrow_mut().push((event_id, self.clock.now()));
        let answer = self.reads.borrow_mut().pop_front().unwrap_or(Ok(()));
        Box::pin(async move { answer })
    }

    fn keep_running(&self, _work: Option<&WorkNote>) {
        not_called::<()>();
    }

    fn reading_since(&self) -> i64 {
        0
    }

    fn carry_on_run(&self) {
        not_called::<()>();
    }

    fn start_run(&self) {
        not_called::<()>();
    }

    fn resume(&self) {
        not_called::<()>();
    }

    fn cancel(&self) {
        not_called::<()>();
    }

    fn run_view(&self) -> Signal<RunView> {
        not_called()
    }

    fn importing(&self) -> Signal<Option<i64>> {
        not_called()
    }

    fn live_check(&self, event_id: i64) -> LocalFuture<Result<Vec<LiveUpdate>, ImportReason>> {
        self.live_at.borrow_mut().push((event_id, self.clock.now()));
        let answer = self.live.borrow_mut().pop_front().unwrap_or(Ok(Vec::new()));
        if matches!(answer, Err(ImportReason::SignedOut)) {
            self.expired.set(true);
        }
        Box::pin(async move { answer })
    }

    fn wait(&self, _duration: Duration) -> LocalFuture<()> {
        not_called()
    }
}
