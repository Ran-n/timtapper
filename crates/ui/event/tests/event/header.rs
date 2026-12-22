/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.674483
+ Revised: 	2026/12/23 00:17:57.401425
*/

//! The header's name, type, date and leader (the Python app's (1.5.0) `tests/ui/test_event_view.py`).

use timtapper_events::{EventChange, EventStore, EventType};
use timtapper_i18n::Lang;
use timtapper_ui_shared::test_support::chosen_option;

use crate::harness::{after, page, stored, with_event};

#[test]
fn header_shows_event() {
    let (setup, id) = with_event("Sunday locals");
    let html = page(&setup, id);
    for text in [
        "value=\"Sunday locals\"",
        "value=\"2026-10-05\"",
        "Roronoa Zoro",
        "Share result",
        "No rounds yet",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
    assert!(chosen_option(&html, "type-option-locals"), "{html}");
}

#[test]
fn rename_saves() {
    let (setup, id) = with_event("Sunday locals");
    after(&setup, id, |h| {
        h.edits.event(&EventChange {
            name: Some("Treasure Cup".into()),
            ..EventChange::default()
        });
    });
    assert_eq!(stored(&setup, id).name, "Treasure Cup");
}

#[test]
fn blank_name_is_rejected_with_message() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            name: Some("   ".into()),
            ..EventChange::default()
        });
    });
    assert_eq!(stored(&setup, id).name, "Sunday locals");
    assert!(html.contains("Could not save: event name is required"), "{html}");
    assert!(
        html.contains("value=\"Sunday locals\""),
        "the field shows what's stored again"
    );
}

#[test]
fn a_refused_edit_is_explained_in_the_users_language() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup.clone().speaking(Lang::Es), id, |h| {
        h.edits.event(&EventChange {
            name: Some(String::new()),
            ..EventChange::default()
        });
    });
    assert!(html.contains(&Lang::Es.translate("event name is required")), "{html}");
}

#[test]
fn type_and_notes() {
    let (setup, id) = with_event("My locals");
    after(&setup, id, |h| {
        h.edits
            .event_type(&h.event, EventType::from_key("regional").expect("a type"));
        h.edits.event(&EventChange {
            notes: Some("Zoro mirror".into()),
            ..EventChange::default()
        });
    });
    let event = stored(&setup, id);
    assert_eq!(
        (event.event_type.key(), event.name.as_str(), event.notes.as_str()),
        ("regional", "My locals", "Zoro mirror")
    );
}

#[test]
fn changing_type_renames_a_suggested_name() {
    let (setup, id) = with_event("Local #3");
    after(&setup, id, |h| {
        h.edits
            .event_type(&h.event, EventType::from_key("regional").expect("a type"));
    });
    assert_eq!(stored(&setup, id).name, "Regional #1");
}

#[test]
fn renamed_type_counts_the_other_events_of_the_new_type() {
    let (setup, id) = with_event("Local #1");
    let mut store = setup.store.clone();
    let other = timtapper_events::NewEvent {
        name: "Regional #1".into(),
        event_type: EventType::from_key("regional").expect("a type"),
        date: "2026-10-01".into(),
        leader: None,
    };
    store.create_event(&other).expect("created");
    after(&setup, id, |h| {
        h.edits
            .event_type(&h.event, EventType::from_key("regional").expect("a type"));
    });
    assert_eq!(stored(&setup, id).name, "Regional #2");
}

#[test]
fn date_picker_saves_the_picked_day() {
    let (setup, id) = with_event("Sunday locals");
    after(&setup, id, |h| {
        h.edits.date(&h.event, "2026-11-01");
    });
    assert_eq!(stored(&setup, id).date, "2026-11-01");
}

#[test]
fn the_date_picker_offers_days_from_2022_to_a_year_ahead() {
    let (setup, id) = with_event("Sunday locals");
    let html = page(&setup, id);
    assert!(
        html.contains("type=\"date\"") && html.contains("min=\"2022-01-01\""),
        "{html}"
    );
}

#[test]
fn change_own_leader_through_picker() {
    let (setup, id) = with_event("Sunday locals");
    after(&setup, id, |h| {
        h.edits.event(&EventChange {
            leader: Some(Some("OP01-024".into())),
            ..EventChange::default()
        });
    });
    assert_eq!(stored(&setup, id).leader.map(|l| l.code).as_deref(), Some("OP01-024"));
}

#[test]
fn a_cleared_date_is_not_saved_and_the_stored_date_is_shown_with_a_notice() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.date(&h.event, "");
    });
    assert_eq!(stored(&setup, id).date, "2026-10-05");
    assert!(html.contains("The date is required"), "{html}");
    assert!(html.contains("value=\"2026-10-05\""), "{html}");
}

#[test]
fn a_cleared_date_says_so_in_the_users_language() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup.clone().speaking(Lang::Es), id, |h| {
        h.edits.date(&h.event, " ");
    });
    assert!(html.contains(&Lang::Es.translate("The date is required")), "{html}");
}

#[test]
fn the_store_field_shows_the_store_and_suggests_the_stores_used() {
    use timtapper_events::{EventChange, EventStore as _};
    let (setup, id) = with_event("Locals");
    let change = EventChange {
        store: Some("Sample Store".into()),
        ..EventChange::default()
    };
    setup.store.clone().update_event(id, &change).expect("saved");
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"store\""), "{html}");
    assert!(html.contains("value=\"Sample Store\""), "{html}");
    assert!(
        html.contains("<option value=\"Sample Store\""),
        "the suggestion: {html}"
    );
}
