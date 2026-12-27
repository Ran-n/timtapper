/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:42:14.088250
+ Revised: 	2026/12/27 06:08:09.337800
*/

//! The owner against a local fake of TCG+ (the importer's own fake server and the client crate's anonymised answers),
//! a real in-memory store, and a recorded reporter and secret store: the list, an import, a run stopped by a block and
//! resumed, a renewal after a 401, a single import taking its turn during a run and during a listing, and two listings
//! sharing one read. No test touches the network.

#[path = "../../../../platform/tcg_importer/tests/importer/server.rs"]
pub(super) mod server;

use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};

use futures_channel::oneshot;
use server::{Reply, Route, Seen, ok, serve, status};
use timtapper_storage::{SharedStore, SqliteStore};
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_tcg_plus::{RunPhase, RunView};

use super::link::{Link, Reporter};
use super::owner::{Command, Owner};
use super::rows::stored_ids;
use super::setup::Wiring;
use super::vault::{Secrets, Vault};

pub(super) const DETAIL: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/event_detail.json");
const HISTORY: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/history_swiss.json");
const STANDINGS: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/standings_swiss.json");
const RESULT: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/event_result.json");
const DECK_NONE: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/deck_none.json");
const FORBIDDEN: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/forbidden.html");
const REFRESH: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/refresh_token.json");
const ENTERED: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/my_event_entered.json");
const PAST: &str = include_str!("../../../../platform/tcg_plus/tests/tcg_plus/fixtures/my_event_history.json");

/// The two past events of the fixture (and the entered one, 2001, in the list test).
pub(super) const FIRST: i64 = 1001;
pub(super) const SECOND: i64 = 1002;

/// The reporter the owner writes to, kept for the assertions.
#[derive(Default)]
pub(super) struct Record {
    pub(super) progress: RefCell<Vec<RunView>>,
    pub(super) expired: RefCell<Vec<bool>>,
    pub(super) importing: RefCell<Vec<Option<i64>>>,
}

impl Reporter for Record {
    fn progress(&self, view: RunView) {
        self.progress.borrow_mut().push(view);
    }

    fn expired(&self) {
        self.expired.borrow_mut().push(true);
    }

    fn clear_expired(&self) {
        self.expired.borrow_mut().push(false);
    }

    fn importing(&self, event: Option<i64>) {
        self.importing.borrow_mut().push(event);
    }
}

/// The secret store, kept in memory: `saved` is what the owner last kept.
#[derive(Default)]
pub(super) struct Keep {
    pub(super) token: RefCell<Option<String>>,
}

impl Secrets for Keep {
    fn load(&self) -> Result<Option<String>, String> {
        Ok(self.token.borrow().clone())
    }

    fn save(&self, token: &str) -> Result<(), String> {
        *self.token.borrow_mut() = Some(token.to_owned());
        Ok(())
    }

    fn forget(&self) -> Result<(), String> {
        *self.token.borrow_mut() = None;
        Ok(())
    }
}

/// Settings kept in a map, as the app's settings are for the queue and the account.
#[derive(Default)]
struct Map(RefCell<HashMap<String, String>>);

impl SettingsStore for Map {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.0.borrow_mut().insert(key.to_owned(), value.to_owned());
        Ok(())
    }
}

/// The saved sign-in of a signed-in owner.
pub(super) const TOKEN: Option<&str> = Some("a-session-token");

/// The route `key`, always answered with `reply`.
pub(super) fn route(key: &str, reply: Reply) -> Route {
    (key.to_owned(), vec![reply])
}

/// The requests whose line starts with `start`.
pub(super) fn sent(seen: &Seen, start: &str) -> Vec<String> {
    seen.lock()
        .expect("not poisoned")
        .iter()
        .filter(|request| request.starts_with(start))
        .cloned()
        .collect()
}

/// One event's answers, as a Swiss event the player played (no deck).
pub(super) fn played(id: i64) -> Vec<Route> {
    vec![
        (format!("/api/user/event/{id}"), vec![ok(DETAIL)]),
        (format!("/api/user/event/{id}/history"), vec![ok(HISTORY)]),
        (format!("/api/user/event/{id}/standing"), vec![ok(STANDINGS)]),
        (format!("/api/user/ranking/event_result/{id}"), vec![ok(RESULT)]),
        (format!("/api/user/event/deck/{id}"), vec![ok(DECK_NONE)]),
    ]
}

pub(super) fn lists() -> Vec<Route> {
    vec![
        ("/api/user/my/event?selected_tab=1".into(), vec![ok(ENTERED)]),
        ("/api/user/my/event?selected_tab=3".into(), vec![ok(PAST)]),
    ]
}

/// The owner, its store and its recorded side, with the fake TCG+ at `base`.
pub(super) struct Rig {
    pub(super) owner: Owner,
    pub(super) store: SharedStore,
    pub(super) record: Rc<Record>,
    pub(super) keep: Rc<Keep>,
}

pub(super) fn make_rig(base: String, token: Option<&str>) -> Rig {
    let store = SharedStore::new(SqliteStore::create_in_memory().expect("a store"));
    let record = Rc::new(Record::default());
    let keep = Rc::new(Keep::default());
    *keep.token.borrow_mut() = token.map(str::to_owned);
    let wiring = Wiring {
        base: Box::new(move || base.clone()),
        pause: Duration::ZERO,
        vault: Vault(keep.clone()),
    };
    let settings: Rc<dyn SettingsStore> = Rc::new(Map::default());
    let owner = Owner::new(store.clone(), settings, Link::new(record.clone()), wiring);
    Rig {
        owner,
        store,
        record,
        keep,
    }
}

pub(super) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
}

/// Takes the background work (a listing's pages, a run's steps) until none is left, as the owner's loop does between
/// the commands.
pub(super) async fn finish_jobs(owner: &mut Owner) {
    while owner.busy() {
        owner.work().await;
    }
}

/// Sends `command` to the owner, takes its background work to the end, and returns the owner's answer.
pub(super) async fn ask<T>(
    owner: &mut Owner,
    make: impl FnOnce(oneshot::Sender<Result<T, ImportReason>>) -> Command,
) -> Result<T, ImportReason> {
    let (reply, answer) = oneshot::channel();
    owner.handle(make(reply)).await;
    finish_jobs(owner).await;
    answer.await.expect("the owner answers")
}

/// The phase of the last progress the owner reported.
pub(super) fn last_phase(record: &Record) -> Option<RunPhase> {
    record.progress.borrow().last().map(|view| view.phase)
}

#[test]
fn an_import_creates_the_event_and_a_signed_out_owner_says_so() {
    let rt = runtime();
    rt.block_on(async {
        let (base, _seen) = serve(played(FIRST)).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        let id = stored(
            &ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
                .await
                .expect("an import"),
        );
        let stored = stored_ids(&rig.store).expect("the store reads");
        assert_eq!(stored.get(&FIRST), Some(&id));
        assert_eq!(rig.record.expired.borrow().last(), Some(&false));
        assert_eq!(*rig.record.importing.borrow(), vec![Some(FIRST), None]);

        let (base, _seen) = serve(played(FIRST)).await;
        let mut signed_out = make_rig(base, None);
        let reason = ask(&mut signed_out.owner, |reply| Command::ImportOne(FIRST, reply))
            .await
            .expect_err("no sign-in saved");
        assert_eq!(reason, ImportReason::SignedOut);
        assert_eq!(signed_out.record.expired.borrow().last(), Some(&true));
    });
}

#[test]
fn a_block_stops_the_run_and_resume_finishes_it() {
    let rt = runtime();
    rt.block_on(async {
        // the first matching route answers: FIRST's details are blocked once, then answer
        let mut routes = lists();
        routes.push((
            format!("/api/user/event/{FIRST}"),
            vec![status(403, FORBIDDEN), ok(DETAIL)],
        ));
        routes.extend(played(FIRST));
        routes.extend(played(SECOND));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        rig.owner.handle(Command::RunAll).await;
        finish_jobs(&mut rig.owner).await;
        assert_eq!(last_phase(&rig.record), Some(RunPhase::Stopped(ImportReason::Blocked)));
        rig.owner.handle(Command::Resume).await;
        finish_jobs(&mut rig.owner).await;
        assert_eq!(last_phase(&rig.record), Some(RunPhase::Finished));
        let stored = stored_ids(&rig.store).expect("the store reads");
        assert_eq!(stored.len(), 2);
    });
}

#[test]
fn a_single_import_is_served_between_two_events_of_a_run() {
    let rt = runtime();
    rt.block_on(async {
        let mut routes = lists();
        routes.extend(played(FIRST));
        routes.extend(played(SECOND));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        rig.owner.handle(Command::RunAll).await;
        while rig.owner.listing.is_some() {
            rig.owner.work().await;
        }
        // one event of the run is done, and the run is still going
        rig.owner.work().await;
        assert!(rig.owner.running);
        let (reply, answer) = oneshot::channel();
        rig.owner.handle(Command::ImportOne(SECOND, reply)).await;
        assert!(answer.await.expect("answered").is_ok());
        assert!(rig.owner.running, "the single import did not end the run");
        finish_jobs(&mut rig.owner).await;
        assert_eq!(last_phase(&rig.record), Some(RunPhase::Finished));
        assert_eq!(stored_ids(&rig.store).expect("reads").len(), 2);
    });
}

#[test]
fn a_single_import_during_a_listing_is_served_and_the_run_goes_on() {
    let rt = runtime();
    rt.block_on(async {
        let mut routes = lists();
        routes.extend(played(FIRST));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        // an "Import all" reads the listing page by page: one page, then the import, then the rest of the run
        rig.owner.handle(Command::RunAll).await;
        rig.owner.work().await;
        assert!(rig.owner.listing.is_some(), "the listing is between its pages");
        assert_eq!(
            last_phase(&rig.record),
            Some(RunPhase::Reading(1)),
            "the run's bar names the page"
        );
        let id = stored(
            &ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
                .await
                .expect("the import"),
        );
        assert_eq!(stored_ids(&rig.store).expect("reads").get(&FIRST), Some(&id));
        finish_jobs(&mut rig.owner).await;
        assert_eq!(last_phase(&rig.record), Some(RunPhase::Finished));
    });
}

#[test]
fn a_401_renews_the_sign_in_once_and_keeps_the_new_token() {
    let rt = runtime();
    rt.block_on(async {
        let mut routes = vec![
            ("/api/user/register/refresh_token".into(), vec![ok(REFRESH)]),
            (format!("/api/user/event/{FIRST}"), vec![status(401, "{}"), ok(DETAIL)]),
        ];
        routes.extend(played(FIRST).into_iter().skip(1));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
            .await
            .expect("the import after the renewal");
        assert_eq!(rig.keep.token.borrow().as_deref(), Some("a-refreshed-token"));
    });
}

#[test]
fn a_sign_out_forgets_a_token_renewed_meanwhile_and_ends_the_run() {
    let rt = runtime();
    rt.block_on(async {
        let mut routes = vec![
            ("/api/user/register/refresh_token".into(), vec![ok(REFRESH)]),
            (format!("/api/user/event/{FIRST}"), vec![status(401, "{}"), ok(DETAIL)]),
        ];
        routes.extend(played(FIRST).into_iter().skip(1));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        // the person signs out while the owner renews: the renewal saves its token after the port forgot the old one
        ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
            .await
            .expect("the import after the renewal");
        rig.owner.running = true;
        rig.owner.handle(Command::SignedOut).await;
        assert_eq!(*rig.keep.token.borrow(), None, "nobody is signed in any more");
        assert_eq!(
            last_phase(&rig.record),
            Some(RunPhase::Idle),
            "the bar offers the import again"
        );
    });
}

#[test]
fn a_sign_out_while_the_list_is_read_ends_its_progress_line() {
    runtime().block_on(async {
        let (base, _seen) = serve(lists()).await;
        let mut rig = make_rig(base, TOKEN);
        rig.owner.handle(Command::RunAll).await;
        assert!(
            rig.owner.listing.is_some() && !rig.owner.running,
            "the pages come first"
        );
        rig.owner.handle(Command::SignedOut).await;
        assert_eq!(last_phase(&rig.record), Some(RunPhase::Idle));
        assert!(!rig.owner.busy());
    });
}

#[test]
fn a_sign_out_leaves_a_newer_sign_in_alone() {
    let rt = runtime();
    rt.block_on(async {
        let (base, _seen) = serve(played(FIRST)).await;
        let mut rig = make_rig(base, Some("a-session-token"));
        ask(&mut rig.owner, |reply| Command::ImportOne(FIRST, reply))
            .await
            .expect("imported");
        *rig.keep.token.borrow_mut() = Some("a-newer-token".into());
        rig.owner.handle(Command::SignedOut).await;
        assert_eq!(rig.keep.token.borrow().as_deref(), Some("a-newer-token"));
    });
}

/// The id of an import that was stored; a question is a failure of the test.
pub(super) fn stored(answer: &timtapper_ui_tcg_plus::ImportAnswer) -> i64 {
    match answer {
        timtapper_ui_tcg_plus::ImportAnswer::Stored(id) => *id,
        timtapper_ui_tcg_plus::ImportAnswer::Ask(_) => panic!("the import asked a question"),
    }
}

/// The kept mark of an unfinished Import all.
fn going(rig: &Rig) -> bool {
    rig.owner.settings.get(timtapper_prefs::TCG_PLUS_RUN_GOING).as_deref() == Some("true")
}

/// Regression: an Import all the app was closed in the middle of waited for the person's Resume.
#[test]
fn an_import_all_cut_short_carries_on_at_the_next_start() {
    runtime().block_on(async {
        let mut routes = lists();
        routes.extend(played(FIRST));
        routes.extend(played(SECOND));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, TOKEN);
        rig.owner.handle(Command::RunAll).await;
        while !rig.owner.running {
            rig.owner.work().await;
        }
        rig.owner.work().await;
        assert!(going(&rig), "one event is in, the other is waiting");
        // the app is closed: what it held in memory goes, the settings and the store stay
        rig.owner.importer = None;
        rig.owner.running = false;
        rig.owner.carry_on();
        finish_jobs(&mut rig.owner).await;
        assert_eq!(stored_ids(&rig.store).expect("reads").len(), 2);
        assert!(!going(&rig), "the run is over");
        rig.owner.carry_on();
        assert!(!rig.owner.busy(), "a finished run is not started again");
    });
}

#[test]
fn a_run_that_needs_the_person_does_not_carry_on_by_itself() {
    runtime().block_on(async {
        let mut routes = lists();
        routes.push((format!("/api/user/event/{FIRST}"), vec![status(403, FORBIDDEN)]));
        let (base, _seen) = serve(routes).await;
        let mut rig = make_rig(base, TOKEN);
        rig.owner.handle(Command::RunAll).await;
        finish_jobs(&mut rig.owner).await;
        assert_eq!(last_phase(&rig.record), Some(RunPhase::Stopped(ImportReason::Blocked)));
        rig.owner.carry_on();
        assert!(!rig.owner.busy(), "a block waits for Resume");
    });
}
