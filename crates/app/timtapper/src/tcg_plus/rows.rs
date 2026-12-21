/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.688524
+ Revised: 	2026/12/21 16:10:31.909716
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
pub fn row(listed: &Listing, stored: &BTreeMap<i64, i64>, today: &str) -> TcgRow {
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
        stored: stored.get(&listed.id).copied(),
    }
}

/// The listed event's name: its series title, else a placeholder with TCG+'s id.
pub fn title_of(listed: &Listing) -> String {
    listed
        .series_title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map_or_else(|| format!("TCG+ event {}", listed.id), str::to_owned)
}

/// The rows of a listing, read against today's day.
#[must_use]
pub fn rows(listed: &[Listing], stored: &BTreeMap<i64, i64>) -> Vec<TcgRow> {
    let today = today_local();
    listed.iter().map(|event| row(event, stored, &today)).collect()
}

/// The stored event `id`, read from the store (the importer's own writes are visible to it).
///
/// # Errors
/// [`StoreError`] when the store can't be read or has no such event.
pub fn event_of(store: &SharedStore, id: i64) -> Result<timtapper_events::Event, StoreError> {
    store.with(|s| s.event(id))
}
