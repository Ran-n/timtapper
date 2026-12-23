/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 12:00:00.000000
+ Revised: 	2026/12/23 03:08:14.255705
*/

//! The set an imported TCG+ event gets: the set its day falls in (`set_on`, as a hand-made event gets it), and the
//! backfill that gives it to the events imported before that, where the person hasn't set or cleared it.

use timtapper_catalog::{LeaderStore, set_codes, set_on};
use timtapper_events::{EventField, StoreError};
use timtapper_storage::SharedStore;
use timtapper_tcg_importer::Shared;

/// The set an event of `day` (`YYYY-MM-DD`) was played in, from the catalogue's sets and their release dates. A store
/// that can't be read says none, and logs it.
pub fn set_on_day(store: SharedStore) -> impl Fn(&str) -> Option<String> + 'static {
    move |day: &str| {
        let leaders = store
            .leaders()
            .inspect_err(|error| tracing::error!(%error, "the leader catalogue couldn't be read for the set"))
            .ok()?;
        let releases = store
            .release_dates()
            .inspect_err(|error| tracing::error!(%error, "the release dates couldn't be read for the set"))
            .ok()?;
        set_on(day, &set_codes(&leaders), &releases)
    }
}

/// Fills the set of every stored TCG+ event that has none, from `set_on_day`, where the person hasn't set or cleared
/// it. Returns how many were filled.
///
/// # Errors
/// [`StoreError`] when the events can't be read or a fill is refused.
pub fn backfill(store: &SharedStore, set_on_day: &dyn Fn(&str) -> Option<String>) -> Result<usize, StoreError> {
    let events = store.with(|s| s.events())?;
    let mut filled = 0;
    for event in events.iter().filter(|event| {
        event.tcg_plus_event_id.is_some() && event.set_code.is_none() && !event.user_set.contains(&EventField::SetCode)
    }) {
        let Some(code) = set_on_day(&event.date) else {
            continue;
        };
        if store.with(|s| s.fill_set_code(event.id, &code))? {
            filled += 1;
        }
    }
    Ok(filled)
}

/// The start-up backfill: logs how many events were filled, or why it couldn't run.
pub fn backfill_at_start(store: &SharedStore) {
    match backfill(store, &set_on_day(store.clone())) {
        Ok(filled) => {
            tracing::info!(target: "timtapper::tcg_import", filled, "TCG+ event sets filled from their dates");
        }
        Err(error) => {
            tracing::error!(target: "timtapper::tcg_import", %error, "the TCG+ event sets couldn't be filled");
        }
    }
}

#[cfg(test)]
mod tests {
    use timtapper_catalog::LeaderStore;
    use timtapper_events::{EventChange, EventField, EventStore, EventType, ImportedEvent};
    use timtapper_storage::{SharedStore, SqliteStore};
    use timtapper_tcg_importer::Shared;

    use super::backfill;

    /// A store with set OP01 in its catalogue and two imported events, neither with a set.
    fn store_with_two_imports() -> SharedStore {
        let mut store = SqliteStore::create_in_memory().expect("a store");
        let leader = timtapper_catalog::LeaderRecord {
            code: "OP01-001".into(),
            name: "Test Leader".into(),
            set_code: "OP01".into(),
            set_name: None,
            colors: Vec::new(),
        };
        store.upsert_leaders(&[leader]).expect("the leader is written");
        for id in [1, 2] {
            store
                .create_imported_event(&imported(id))
                .expect("the event is imported");
        }
        SharedStore::new(store)
    }

    fn imported(tcg_plus_event_id: i64) -> ImportedEvent {
        ImportedEvent {
            tcg_plus_event_id,
            refreshed_at: "2026-12-22 10:00:00".into(),
            name: format!("Store {tcg_plus_event_id}"),
            event_type: EventType::from_key("other").expect("a known type"),
            date: "2026-12-14".into(),
            leader: None,
            notes: String::new(),
            placement: None,
            players: None,
            dropped: false,
            finished: false,
            store: String::new(),
            place: None,
            set_code: None,
            rounds: Vec::new(),
        }
    }

    #[test]
    fn the_backfill_fills_the_imported_events_without_a_set_once() {
        let store = store_with_two_imports();
        assert_eq!(backfill(&store, &|_: &str| Some("OP01".to_owned())).expect("filled"), 2);
        let events = store.with(|s| s.events()).expect("reads");
        assert!(events.iter().all(|e| e.set_code.as_deref() == Some("OP01")));
        assert!(
            events.iter().all(|e| !e.user_set.contains(&EventField::SetCode)),
            "the backfill is not the person's change"
        );
        assert_eq!(
            backfill(&store, &|_: &str| Some("OP01".to_owned())).expect("filled again"),
            0,
            "a second run changes nothing"
        );
    }

    #[test]
    fn a_set_the_person_cleared_is_left_alone() {
        let store = store_with_two_imports();
        let first = store.with(|s| s.events()).expect("reads")[0].id;
        let set = EventChange {
            set_code: Some(Some("OP01".into())),
            ..EventChange::default()
        };
        store.with(|s| s.update_event(first, &set)).expect("the set is kept");
        let cleared = EventChange {
            set_code: Some(None),
            ..EventChange::default()
        };
        store
            .with(|s| s.update_event(first, &cleared))
            .expect("the change is kept");
        assert_eq!(
            backfill(&store, &|_: &str| Some("OP01".to_owned())).expect("filled"),
            1,
            "only the other event"
        );
        let event = store.with(|s| s.event(first)).expect("reads");
        assert_eq!(event.set_code, None);
    }

    #[test]
    fn a_day_before_every_set_fills_nothing() {
        let store = store_with_two_imports();
        assert_eq!(backfill(&store, &|_: &str| None).expect("filled"), 0);
    }
}
