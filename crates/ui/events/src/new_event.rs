/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:22.210765
+ Revised: 	2026/12/05 22:26:55.779727
*/

//! "New event" (`ui/events_view.py`'s `new_event` and `ui/context.py`'s `new_event`): a locals today with the leader
//! you used last, named by the type's template and numbering ("Locals #4" after three), in the set out on that day.
//! It stays a draft until something on it changes.

use timtapper_catalog::{LeaderStore, set_codes, set_on};
use timtapper_events::{Event, EventChange, EventStore, EventType, NewEvent, StoreError, suggest_name};
use timtapper_i18n::{Translate, event_name_template};
use timtapper_storage::SharedStore;

/// The type a new event starts as.
const NEW_EVENT_TYPE: &str = "locals";

/// Creates the new event in `store` for `today`, worded in the reader's language.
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
    let event = store.create_event(&NewEvent {
        name,
        event_type,
        date: today.to_owned(),
        leader,
    })?;
    let leaders = store.leaders()?;
    let Some(played_in) = set_on(today, &set_codes(&leaders), &store.release_dates()?) else {
        return Ok(event);
    };
    store.update_event(
        event.id,
        &EventChange {
            set_code: Some(Some(played_in)),
            ..EventChange::default()
        },
    )
}
