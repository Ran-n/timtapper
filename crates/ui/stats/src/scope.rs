/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.218501
+ Revised: 	2026/12/23 02:16:43.260191
*/

//! The filters in words (the Python app's (1.5.0) `ui/stats_view.py`'s `scope_label`), for the share cards: "Playing
//! Nami · Locals · OP05", or "All leaders" when not narrowed to one.

use std::collections::BTreeMap;

use timtapper_catalog::{Leader, stage_label};
use timtapper_i18n::{Translate, event_type_label, fill};
use timtapper_stats::Filters;

/// `filters` in words.
#[must_use]
pub fn scope_label(filters: &Filters, leaders: &BTreeMap<String, Leader>, tr: Translate<'_>) -> String {
    let leader = filters
        .own_leader
        .as_ref()
        .map(|code| leaders.get(code).map_or(code.as_str(), |l| l.name.as_str()));
    let mut scope = match leader {
        Some(name) => fill(&tr("Playing {leader}"), &[("leader", name)]),
        None => tr("All leaders"),
    };
    if let Some(kind) = filters.event_type {
        scope.push_str(" · ");
        scope.push_str(&event_type_label(tr, kind.key()));
    }
    if let Some(set) = &filters.set_code {
        scope.push_str(" · ");
        scope.push_str(&stage_label(set, filters.stage));
    }
    scope
}
