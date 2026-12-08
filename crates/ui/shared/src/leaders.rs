/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.009970
+ Revised: 	2026/12/08 13:00:08.785237
*/

//! The leader catalogue as screens use it: every leader by card code, read from the shared database once per change
//! (a memo on the store's revision, provided by the shell, so a screen of many tiles reads it once), and an event's
//! leader with its catalogue colours.

use std::{collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;

use timtapper_catalog::{Leader, LeaderStore};
use timtapper_events::LeaderRef;

use crate::use_services;

/// The catalogue every screen shares: read again only when the store changes (a write bumps its revision).
#[derive(Clone, Copy)]
struct Catalogue(Memo<Rc<BTreeMap<String, Leader>>>);

/// Provides the shared catalogue: call once, below the services, in the shell (and the test harness).
pub fn provide_leaders() {
    let services = use_services();
    let memo = use_memo(move || {
        let leaders = services.read(LeaderStore::leaders).unwrap_or_else(|e| {
            tracing::error!(error = %e, "leaders unreadable");
            Vec::new()
        });
        Rc::new(
            leaders
                .into_iter()
                .map(|l| (l.code.clone(), l))
                .collect::<BTreeMap<_, _>>(),
        )
    });
    use_context_provider(|| Catalogue(memo));
}

/// Every leader in the catalogue by card code; empty (and logged) when the database can't be read. Subscribes the
/// caller to the next change.
///
/// # Panics
/// Outside the shell, which provides the catalogue ([`provide_leaders`]).
#[must_use]
pub fn use_leaders() -> Rc<BTreeMap<String, Leader>> {
    let Catalogue(memo) = use_context();
    memo()
}

/// `reference` as the catalogue knows it (name and colours); a leader the catalogue lacks keeps the event's name and
/// has no colours.
#[must_use]
pub fn leader_of(reference: &LeaderRef, leaders: &BTreeMap<String, Leader>) -> Leader {
    leaders.get(&reference.code).cloned().unwrap_or_else(|| Leader {
        id: 0,
        code: reference.code.clone(),
        name: reference.name.clone(),
        set_code: None,
        colors: Vec::new(),
    })
}
