/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:17.788959
+ Revised: 	2026/12/23 02:35:10.564339
*/

//! The importer against a local fake of TCG+ (anonymised fixtures from the client crate) and a real in-memory store.
//! No test touches the network.

mod ask;
mod import;
mod listing;
mod reasons;
mod run;
mod server;
mod token;

use std::time::Duration;

use std::{cell::RefCell, rc::Rc};

use server::{Reply, Route, ok};
use timtapper_catalog::{LeaderRecord, LeaderStore};
use timtapper_events::{EventStore, StoreError};
use timtapper_storage::SqliteStore;
use timtapper_tcg_importer::{Importer, Queue, TokenVault};
use timtapper_tcg_plus::TcgPlus;

/// The session token the fake TCG+ is signed in with.
pub const TOKEN: &str = "a-session-token";
/// The new token a refresh gives.
pub const REFRESHED: &str = "a-refreshed-token";

/// An anonymised TCG+ answer, a fixture of the client crate.
pub const DETAIL: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/event_detail.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const HISTORY: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/history_swiss.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const STANDINGS: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/standings_swiss.json");

/// A table as TCG+ sends it for one-player rows: an empty team name, the player under `users`, and a hidden row.
pub const STANDINGS_ONE_PLAYER: &str =
    include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/standings_one_player_rows.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const RESULT: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/event_result.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const DECK_NONE: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/deck_none.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const FORBIDDEN: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/forbidden.html");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const DECK: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/deck_registered.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const RECIPE: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/recipe_object.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const REFRESH: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/refresh_token.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const NOT_PLAYED: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/match_not_found.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const BATTLE_ROYALE: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/history_battle_royale.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const ENTERED: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/my_event_entered.json");
/// An anonymised TCG+ answer, a fixture of the client crate.
pub const PAST: &str = include_str!("../../../tcg_plus/tests/tcg_plus/fixtures/my_event_history.json");

/// A client for `base`, with no pause between calls.
///
/// # Panics
/// When the client can't be made (a test bug).
#[must_use]
pub fn tcg(base: &str) -> TcgPlus {
    TcgPlus::new(base, TOKEN, None)
        .expect("a client")
        .with_pause(Duration::ZERO)
}

/// The routes of a finished Swiss event `id` the player played: details, rounds, standings and final results. Add
/// [`no_deck`] or [`with_deck`] for its deck.
#[must_use]
pub fn event_routes(id: i64) -> Vec<Route> {
    vec![
        (format!("/api/user/event/{id}"), vec![ok(DETAIL)]),
        (format!("/api/user/event/{id}/history"), vec![ok(HISTORY)]),
        (format!("/api/user/event/{id}/standing"), vec![ok(STANDINGS)]),
        (format!("/api/user/ranking/event_result/{id}"), vec![ok(RESULT)]),
    ]
}

/// The event has no registered deck.
#[must_use]
pub fn no_deck(id: i64) -> Route {
    (format!("/api/user/event/deck/{id}"), vec![ok(DECK_NONE)])
}

/// The event's registered deck, whose recipe gives the leader `OP01-001` (a card the test catalogue holds).
#[must_use]
pub fn with_leader_deck(id: i64) -> Vec<Route> {
    vec![
        (format!("/api/user/event/deck/{id}"), vec![ok(DECK)]),
        (
            "/api/user/deck/recipe".into(),
            vec![ok(
                r#"{"success":{"extra_deck":{"card_number":"OP01-001","type":"Leader"}}}"#,
            )],
        ),
    ]
}

/// The event's registered deck, whose recipe gives a leader.
#[must_use]
pub fn with_deck(id: i64) -> Vec<Route> {
    vec![
        (format!("/api/user/event/deck/{id}"), vec![ok(DECK)]),
        ("/api/user/deck/recipe".into(), vec![ok(RECIPE)]),
    ]
}

/// The routes of a whole event the player played, without a deck.
#[must_use]
pub fn played(id: i64) -> Vec<Route> {
    let mut routes = event_routes(id);
    routes.push(no_deck(id));
    routes
}

/// The routes of the player's lists: entered (none) and past (the fixture's two events, 1001 and 1002).
#[must_use]
pub fn list_routes() -> Vec<Route> {
    vec![
        ("/api/user/my/event?selected_tab=1".into(), vec![ok(ENTERED)]),
        ("/api/user/my/event?selected_tab=3".into(), vec![ok(PAST)]),
    ]
}

/// The route of a refresh that gives a new token.
#[must_use]
pub fn refresh_route(replies: Vec<Reply>) -> Route {
    ("/api/user/register/refresh_token".into(), replies)
}

/// A call that TCG+ refuses as a firewall block, then answers again.
#[must_use]
pub fn blocked_then(path: &str) -> Route {
    (path.into(), vec![server::status(403, FORBIDDEN), ok(DETAIL)])
}

/// A call for an event the player didn't play.
#[must_use]
pub fn not_played(path: String) -> Route {
    (path, vec![server::status(400, NOT_PLAYED)])
}

/// A battle royale's history.
#[must_use]
pub fn battle_royale(id: i64) -> Route {
    (format!("/api/user/event/{id}/history"), vec![ok(BATTLE_ROYALE)])
}

/// The sign-in token kept in the vault: shared so a test can read what was saved.
#[derive(Clone, Default)]
pub struct Vault(pub Rc<RefCell<Option<String>>>);

impl TokenVault for Vault {
    fn load(&self) -> Option<String> {
        self.0.borrow().clone()
    }

    fn save(&self, token: &str) -> Result<(), String> {
        *self.0.borrow_mut() = Some(token.to_owned());
        Ok(())
    }
}

/// The queue kept in memory, shared so a test can read it (the queue and its check list).
#[derive(Clone, Default)]
pub struct MemQueue(pub Rc<RefCell<Vec<i64>>>, pub Rc<RefCell<Vec<i64>>>);

impl Queue for MemQueue {
    fn load(&self) -> Vec<i64> {
        self.0.borrow().clone()
    }

    fn save(&self, ids: &[i64]) -> Result<(), String> {
        *self.0.borrow_mut() = ids.to_vec();
        Ok(())
    }

    fn load_check(&self) -> Vec<i64> {
        self.1.borrow().clone()
    }

    fn save_check(&self, ids: &[i64]) -> Result<(), String> {
        *self.1.borrow_mut() = ids.to_vec();
        Ok(())
    }
}

/// A queue the device refuses to save.
pub struct RefusingQueue(pub Vec<i64>);

impl Queue for RefusingQueue {
    fn load(&self) -> Vec<i64> {
        self.0.clone()
    }

    fn save(&self, _ids: &[i64]) -> Result<(), String> {
        Err("the disk is full".into())
    }

    fn load_check(&self) -> Vec<i64> {
        Vec::new()
    }

    fn save_check(&self, _ids: &[i64]) -> Result<(), String> {
        Err("the disk is full".into())
    }
}

/// A new in-memory store, shared with the importer the way the app shares its own, with one leader (`OP01-001`) in its
/// catalogue.
///
/// # Panics
/// When the in-memory store can't be made (a test bug).
#[must_use]
pub fn store() -> RefCell<SqliteStore> {
    let mut store = SqliteStore::create_in_memory().expect("a store");
    let leader = LeaderRecord {
        code: "OP01-001".into(),
        name: "Test Leader".into(),
        set_code: "OP01".into(),
        set_name: None,
        colors: Vec::new(),
    };
    store.upsert_leaders(&[leader]).expect("the leader is written");
    RefCell::new(store)
}

/// An importer for `tcg` with the given vault and queue; no card code is a leader here, so a deck's leader is left out
/// (the store refuses a leader its catalogue doesn't hold).
pub fn importer<Q: Queue>(tcg: TcgPlus, vault: &Vault, queue: Q) -> Importer<Vault, Q> {
    Importer::new(tcg, vault.clone(), queue)
}

/// The stored events with a TCG+ id, by that id: how many are stored under it.
///
/// # Panics
/// When the store can't be read (a test bug).
#[must_use]
pub fn stored_under(store: &RefCell<SqliteStore>, id: i64) -> usize {
    let events = store.borrow().events().expect("reads");
    events.iter().filter(|e| e.tcg_plus_event_id == Some(id)).count()
}

/// The store's error as the test reads it (only for messages).
#[must_use]
pub fn describe(error: &StoreError) -> String {
    error.to_string()
}
