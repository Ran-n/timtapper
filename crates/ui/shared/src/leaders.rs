/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.009970
+ Revised: 	2026/12/05 21:53:21.009970
*/

//! The leader catalogue as screens use it: every leader by card code, read from the shared database (and read
//! again after a write, such as a leader update), and an event's leader with its catalogue colours.

use std::{collections::BTreeMap, rc::Rc};

use timtapper_catalog::{Leader, LeaderStore};
use timtapper_events::LeaderRef;

use crate::use_services;

/// Every leader in the catalogue by card code; empty (and logged) when the database can't be read.
#[must_use]
pub fn use_leaders() -> Rc<BTreeMap<String, Leader>> {
    let services = use_services();
    let leaders = services.read(LeaderStore::leaders).unwrap_or_else(|e| {
        tracing::error!(error = %e, "leaders unreadable");
        Vec::new()
    });
    Rc::new(leaders.into_iter().map(|l| (l.code.clone(), l)).collect())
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
