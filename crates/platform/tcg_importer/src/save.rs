/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.716231
+ Revised: 	2026/12/21 15:24:53.750637
*/

//! Writing a gathered event to the store: created when TCG+'s id is new, else merged into the stored one (which keeps
//! what the person changed), and its standings table saved as the round it is.

use timtapper_events::{EventStore, ImportedEvent, StandingRow, StoreError};

/// What a save did.
pub(crate) struct Saved {
    /// The stored event's id.
    pub(crate) event_id: i64,
    /// Whether the event was new (false: merged into the one stored).
    pub(crate) created: bool,
}

/// Stores `incoming` (creating or merging it) and, when `table_round` is a round and `standings` has rows, saves the
/// table as that round's.
pub(crate) fn save(
    store: &mut dyn EventStore,
    incoming: &ImportedEvent,
    standings: &[StandingRow],
    table_round: Option<u32>,
) -> Result<Saved, StoreError> {
    let (event_id, created) = match store.event_by_tcg_plus_id(incoming.tcg_plus_event_id)? {
        Some(stored) => (store.merge_imported_event(stored.id, incoming)?.id, false),
        None => (store.create_imported_event(incoming)?.id, true),
    };
    if let Some(round) = table_round.filter(|round| *round >= 1)
        && !standings.is_empty()
    {
        store.replace_standings(event_id, round, standings)?;
    }
    Ok(Saved { event_id, created })
}
