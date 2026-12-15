/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:22.210765
+ Revised: 	2026/12/15 15:01:54.651533
*/

//! "New event" (the Python app's (1.5.0) `ui/events_view.py`'s `new_event` and the Python app's (1.5.0)
//! `ui/context.py`'s `new_event`): a locals today with the leader you used last, named by the type's template and
//! numbering ("Locals #4" after three), in the set out on that day. It stays a draft until something on it changes.

use timtapper_catalog::{LeaderStore, set_codes, set_on};
use timtapper_events::{Event, EventChange, EventStore, EventType, NewEvent, StoreError, suggest_name};
use timtapper_i18n::{Translate, event_name_template};
use timtapper_storage::SharedStore;

/// The type a new event starts as.
const NEW_EVENT_TYPE: &str = "locals";

/// Creates the new event in `store` for `today`, worded in the reader's language.
///
/// The set is worked out before anything is written, so a failed read creates nothing. The set is then saved as a
/// second change; if that fails the event is removed again, so no half-made "Locals #N" is kept.
///
/// # Errors
/// What the store refused or failed with; nothing was created then.
pub fn create_new_event(store: &mut SharedStore, today: &str, tr: Translate<'_>) -> Result<Event, StoreError> {
    let event_type =
        EventType::from_key(NEW_EVENT_TYPE).ok_or_else(|| StoreError::Database("no locals type".into()))?;
    let names = store.names_of_type(event_type, None)?;
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let name = suggest_name(&event_name_template(tr, NEW_EVENT_TYPE), &names);
    let leader = store.last_used_leader()?.map(|l| l.code);
    let played_in = set_for(store, today)?;
    let event = store.create_event(&NewEvent {
        name,
        event_type,
        date: today.to_owned(),
        leader,
    })?;
    let Some(set_code) = played_in else {
        return Ok(event);
    };
    let change = EventChange {
        set_code: Some(Some(set_code)),
        ..EventChange::default()
    };
    store
        .update_event(event.id, &change)
        .inspect_err(|_| undo_new_event(store, event.id))
}

/// The set `today` falls in, read from the catalogue and the release dates.
fn set_for(store: &SharedStore, today: &str) -> Result<Option<String>, StoreError> {
    let leaders = store.leaders()?;
    Ok(set_on(today, &set_codes(&leaders), &store.release_dates()?))
}

/// Removes the event that a failed change left behind. A failure to remove it is logged; the caller's error is the
/// answer either way.
fn undo_new_event(store: &mut SharedStore, id: i64) {
    if let Err(e) = store.delete_event(id) {
        tracing::error!(event = id, error = %e, "new event left behind after its set failed to save");
    }
}
