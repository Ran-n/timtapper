/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 12:37:39.640196
+ Revised: 	2026/12/08 12:37:39.640196
*/

//! Changes the database refuses on the event screen: a deleted event, a new round, a field of the event and of a
//! round. Each time the person reads why in their language and the screen shows what is stored.

use timtapper_events::{EventChange, EventStore, Kind, NewRound, RoundChange, StoreError};
use timtapper_i18n::{Lang, fill};
use timtapper_storage::Write;

use crate::harness::{after, stored, with_event};

/// The notice for a database that failed with `detail`, in `lang`.
fn told(lang: Lang, detail: &str) -> String {
    fill(
        &lang.translate("Could not save the change ({error})"),
        &[("error", detail)],
    )
}

#[test]
fn a_refused_delete_keeps_the_event() {
    for lang in [Lang::En, Lang::Gl] {
        let (setup, id) = with_event("Sunday locals");
        let setup = setup.speaking(lang);
        setup
            .store
            .fail_next(Write::DeleteEvent, StoreError::Database("locked".into()));
        let html = after(&setup, id, move |h| {
            assert!(!h.edits.guard(|s| s.delete_event(id)), "not deleted");
        });
        assert!(html.contains(&told(lang, "locked")), "{lang:?}: {html}");
        assert_eq!(stored(&setup, id).name, "Sunday locals");
        assert!(html.contains("value=\"Sunday locals\""), "the event is still shown");
    }
}

#[test]
fn a_failed_new_round_adds_nothing() {
    for lang in [Lang::En, Lang::Es] {
        let (setup, id) = with_event("Sunday locals");
        let setup = setup.speaking(lang);
        setup
            .store
            .fail_next(Write::AddRound, StoreError::Database("disk full".into()));
        let html = after(&setup, id, |h| h.edits.add_round(Kind::Swiss, Some("OP01-060".into())));
        assert!(html.contains(&told(lang, "disk full")), "{lang:?}: {html}");
        assert!(stored(&setup, id).rounds.is_empty());
        assert!(
            html.contains(&lang.translate("No rounds yet — add one when you sit down to play.")),
            "the screen shows no round"
        );
    }
}

#[test]
fn a_failed_event_write_shows_the_stored_value_again() {
    for lang in [Lang::En, Lang::Es] {
        let (setup, id) = with_event("Sunday locals");
        let setup = setup.speaking(lang);
        setup
            .store
            .fail_next(Write::UpdateEvent, StoreError::Database("disk full".into()));
        let html = after(&setup, id, |h| {
            h.edits.event(&EventChange {
                name: Some("Treasure Cup".into()),
                ..EventChange::default()
            });
        });
        assert!(html.contains(&told(lang, "disk full")), "{lang:?}: {html}");
        assert_eq!(stored(&setup, id).name, "Sunday locals");
        assert!(
            html.contains("value=\"Sunday locals\""),
            "the field shows what's stored"
        );
    }
}

#[test]
fn a_failed_round_write_keeps_the_round_as_stored() {
    for lang in [Lang::En, Lang::Gl] {
        let (setup, id) = with_event("Sunday locals");
        let setup = setup.speaking(lang);
        let mut store = setup.store.clone();
        store
            .add_round(
                id,
                &NewRound {
                    opponent: Some("OP01-060".into()),
                    kind: Kind::Swiss,
                    best_of: None,
                },
            )
            .expect("a round");
        setup
            .store
            .fail_next(Write::UpdateRound, StoreError::Database("disk full".into()));
        let html = after(&setup, id, |h| {
            h.edits.round(
                1,
                &RoundChange {
                    notes: Some("took the die".into()),
                    ..RoundChange::default()
                },
            );
        });
        assert!(html.contains(&told(lang, "disk full")), "{lang:?}: {html}");
        assert_eq!(stored(&setup, id).rounds[0].notes, "", "no note stored");
        assert!(!html.contains("took the die"), "the round shows what's stored");
    }
}
