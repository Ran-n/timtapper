/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.688524
+ Revised: 	2026/12/27 06:08:09.506090
*/

//! The rows of TCG+'s listing as the screen shows them, and the stored events' TCG+ ids (one read of the store).

use std::collections::BTreeMap;

use timtapper_clock::today_local;
use timtapper_events::StoreError;
use timtapper_storage::SharedStore;
use timtapper_tcg_importer::{Listing, Shared};
use timtapper_ui_tcg_plus::TcgRow;

/// The TCG+ id of each stored TCG+ event, with the stored event's id.
///
/// # Errors
/// [`StoreError`] when the store can't be read.
pub fn stored_ids(store: &SharedStore) -> Result<BTreeMap<i64, i64>, StoreError> {
    let events = store.with(|s| s.events())?;
    Ok(events
        .iter()
        .filter_map(|event| event.tcg_plus_event_id.map(|tcg| (tcg, event.id)))
        .collect())
}

/// One listed event as its row: the name (or a placeholder), the store, the day, and whether it starts today.
#[must_use]
pub fn row(listed: &Listing, stored: &BTreeMap<i64, i64>, today: &str, checking: &[i64]) -> TcgRow {
    let date = listed
        .start
        .as_deref()
        .map(|start| start.chars().take(10).collect::<String>());
    TcgRow {
        tcg_id: listed.id,
        title: title_of(listed),
        store: listed.organizer.clone().filter(|name| !name.trim().is_empty()),
        today: date.as_deref() == Some(today),
        date,
        start: listed.start.clone(),
        stored: stored.get(&listed.id).copied(),
        check: checking.contains(&listed.id),
    }
}

/// The listed event's short name (see `short_name`): its series title without the game, type and date, else the store, else
/// a placeholder with TCG+'s id.
pub fn title_of(listed: &Listing) -> String {
    timtapper_tcg_import::short_name(listed.series_title.as_deref(), listed.organizer.as_deref())
        .unwrap_or_else(|| format!("TCG+ event {}", listed.id))
}

/// The rows of a listing, read against today's day; the events set aside to be checked are marked.
#[must_use]
pub fn rows(listed: &[Listing], stored: &BTreeMap<i64, i64>, checking: &[i64]) -> Vec<TcgRow> {
    let today = today_local();
    listed
        .iter()
        .map(|event| row(event, stored, &today, checking))
        .collect()
}

/// The stored event `id`, read from the store (the importer's own writes are visible to it).
///
/// # Errors
/// [`StoreError`] when the store can't be read or has no such event.
pub fn event_of(store: &SharedStore, id: i64) -> Result<timtapper_events::Event, StoreError> {
    store.with(|s| s.event(id))
}
