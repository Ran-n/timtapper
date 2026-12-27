/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:21.052891
+ Revised: 	2026/12/27 06:08:12.054609
*/

//! A scripted TCG+ port and the page that shows the screens with it, rendered to HTML (dioxus-ssr).

use std::{cell::RefCell, rc::Rc, time::Duration};

use dioxus::prelude::*;
use timtapper_i18n::Lang;
use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, ImportReason, WithdrawAnswer};
use timtapper_ui_shared::{
    LocalFuture,
    test_support::{Harness, Setup},
};
use timtapper_ui_tcg_plus::{
    Account, ImportAnswer, ListingView, LiveNotices, LiveUpdate, MINE, RememberEmail, RunView, TcgPlusEntry,
    TcgPlusPort, TcgPlusScreen, TcgPlusSection, TcgRow, UndoCopyMerge, UpcomingView, WorkNote,
};

/// What the scripted port answers.
#[derive(Clone, PartialEq)]
pub struct Scene {
    /// Whether a sign-in is saved.
    pub signed_in: bool,
    /// The cached account.
    pub account: Option<Account>,
    /// Whether TCG+ reported the sign-in expired.
    pub expired: bool,
    /// The listing's answer.
    pub listing: Result<Vec<TcgRow>, ImportReason>,
    /// The run's progress.
    pub run: RunView,
    /// Whether the system blocks the app's notifications.
    pub blocked: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            signed_in: true,
            account: Some(Account {
                name: Some("Ana Ejemplo".to_owned()),
                member: Some("000123".to_owned()),
            }),
            expired: false,
            listing: Ok(Vec::new()),
            run: RunView::idle(),
            blocked: false,
        }
    }
}

/// The scripted port: answers from its scene, and keeps the run's progress in a signal.
struct Scripted {
    scene: Scene,
    progress: Signal<RunView>,
    expired: Signal<bool>,
    importing: Signal<Option<i64>>,
    notices: RefCell<bool>,
    remember: RefCell<bool>,
}

impl TcgPlusPort for Scripted {
    fn signed_in(&self) -> bool {
        self.scene.signed_in
    }

    fn account(&self) -> Option<Account> {
        self.scene.signed_in.then(|| {
            self.scene.account.clone().unwrap_or(Account {
                name: None,
                member: None,
            })
        })
    }

    fn expired(&self) -> Signal<bool> {
        self.expired
    }

    fn live_notices(&self) -> bool {
        *self.notices.borrow()
    }

    fn set_live_notices(&self, notices: LiveNotices) {
        *self.notices.borrow_mut() = notices == LiveNotices::On;
    }

    fn system_notice(&self, _channel: &str, _title: &str, _text: &str) {}

    fn on_screen(&self) -> Option<bool> {
        None
    }

    fn system_notices_blocked(&self) -> bool {
        self.scene.blocked
    }

    fn remember_email(&self) -> bool {
        *self.remember.borrow()
    }

    fn set_remember_email(&self, choice: RememberEmail) {
        *self.remember.borrow_mut() = choice == RememberEmail::On;
    }

    fn sign_in(&self, _lang: Lang) -> LocalFuture<Result<(), String>> {
        Box::pin(async { Ok(()) })
    }

    fn sign_out(&self) {}

    fn refresh_account(&self) -> LocalFuture<Result<Account, ImportReason>> {
        let answer = self.scene.account.clone().ok_or(ImportReason::Other);
        Box::pin(async move { answer })
    }

    fn listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        let answer = self.scene.listing.clone().map(scene_view);
        Box::pin(async move { answer })
    }

    fn refresh_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        self.listing()
    }

    fn older_listing(&self) -> LocalFuture<Result<ListingView, ImportReason>> {
        self.listing()
    }

    fn upcoming(&self) -> LocalFuture<Result<UpcomingView, ImportReason>> {
        Box::pin(async { Ok(UpcomingView::default()) })
    }

    fn choose_upcoming_store(&self, _store: String) {}

    fn choose_upcoming_km(&self, _km: u32) {}

    fn questionnaire(&self, _event: i64) -> LocalFuture<Result<EntryForm, ImportReason>> {
        Box::pin(async { Ok(EntryForm::default()) })
    }

    fn enter(&self, _event: i64, _answers: Vec<FormAnswer>) -> LocalFuture<Result<EntryAnswer, ImportReason>> {
        Box::pin(async { Ok(EntryAnswer::Entered) })
    }

    fn withdraw(&self, _event: i64) -> LocalFuture<Result<WithdrawAnswer, ImportReason>> {
        Box::pin(async { Ok(WithdrawAnswer::Withdrawn) })
    }

    fn saved_tab(&self) -> String {
        MINE.to_owned()
    }

    fn save_tab(&self, _tab: &str) {}

    fn import_one(&self, _tcg_id: i64) -> LocalFuture<Result<ImportAnswer, ImportReason>> {
        Box::pin(async { Ok(ImportAnswer::Stored(1)) })
    }

    fn link(&self, _tcg_id: i64, event_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        Box::pin(async move { Ok(event_id) })
    }

    fn keep_both(&self, _tcg_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        Box::pin(async { Ok(1) })
    }

    fn undo_link(&self) -> LocalFuture<Result<(), ImportReason>> {
        Box::pin(async { Ok(()) })
    }

    fn entered_today(&self) -> LocalFuture<Result<Vec<TcgRow>, ImportReason>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn merge_copy(&self, _imported_id: i64, event_id: i64) -> LocalFuture<Result<i64, ImportReason>> {
        Box::pin(async move { Ok(event_id) })
    }

    fn refresh(&self, _event_id: i64) -> LocalFuture<Result<(), ImportReason>> {
        Box::pin(async { Ok(()) })
    }

    fn keep_running(&self, _work: Option<&WorkNote>) {}

    fn reading_since(&self) -> i64 {
        0
    }

    fn carry_on_run(&self) {}

    fn start_run(&self) {}

    fn resume(&self) {}

    fn cancel(&self) {}

    fn importing(&self) -> Signal<Option<i64>> {
        self.importing
    }

    fn run_view(&self) -> Signal<RunView> {
        self.progress
    }

    fn live_check(&self, _event_id: i64) -> LocalFuture<Result<Vec<LiveUpdate>, ImportReason>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn wait(&self, _duration: Duration) -> LocalFuture<()> {
        Box::pin(std::future::pending())
    }
}

/// What the page shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Show {
    /// The Settings section.
    Section,
    /// The "From TCG+" screen.
    Screen,
    /// The Events top bar's entry button.
    Entry,
    /// The inline Undo of an event-menu merge.
    Undo,
}

/// The page under test: the scene's port, then what `show` names.
#[component]
fn Page(scene: Scene, show: Show) -> Element {
    let progress = use_signal(|| scene.run.clone());
    let expired = use_signal(|| scene.expired);
    let importing = use_signal(|| None::<i64>);
    let port: Rc<dyn TcgPlusPort> = use_hook(|| {
        Rc::new(Scripted {
            scene: scene.clone(),
            progress,
            expired,
            importing,
            notices: RefCell::new(true),
            remember: RefCell::new(false),
        })
    });
    use_context_provider(move || port.clone());
    match show {
        Show::Section => rsx! { TcgPlusSection {} },
        Show::Entry => rsx! { TcgPlusEntry { on_open: Callback::new(|()| {}) } },
        Show::Undo => rsx! { UndoCopyMerge { on_undone: Callback::new(|()| {}) } },
        Show::Screen => rsx! { TcgPlusScreen { on_back: Callback::new(|()| {}), on_open: Callback::new(|_: i64| {}) } },
    }
}

/// Renders what `show` names for `scene` in `setup`'s language and theme.
#[must_use]
pub fn page(scene: Scene, show: Show, setup: Setup) -> String {
    timtapper_ui_shared::test_support::render_with(
        |(scene, show, setup): (Scene, Show, Setup)| {
            rsx! {
                Harness { setup, Page { scene, show } }
            }
        },
        (scene, show, setup),
    )
}

/// The scene's rows as the kept list shows them: the whole list, read now, with nothing older to load.
fn scene_view(rows: Vec<TcgRow>) -> ListingView {
    ListingView {
        rows,
        updated: Some("2026-12-22 18:04".to_owned()),
        more: false,
    }
}
