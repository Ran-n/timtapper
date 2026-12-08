/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:27.213853
+ Revised: 	2026/12/02 21:15:27.798547
*/

//! Where you finished and how many played: optional, in range, and the placement within the field.

use timtapper_events::{COUNT_MAX, EventChange, EventStore, Refusal};

use crate::harness::{fresh, refusal, sample_event};

use Count::{Clear, Keep, To};

/// What a change does to one count.
#[derive(Clone, Copy)]
enum Count {
    Keep,
    Clear,
    To(u32),
}

fn standing(placement: Count, players: Count) -> EventChange {
    let field = |count| match count {
        Keep => None,
        Clear => Some(None),
        To(n) => Some(Some(n)),
    };
    EventChange {
        placement: field(placement),
        players: field(players),
        ..EventChange::default()
    }
}

#[test]
fn placement_and_players_are_optional_and_editable() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    assert_eq!((ev.placement, ev.players), (None, None));
    let ev = store.update_event(ev.id, &standing(To(3), To(32))).expect("set");
    assert_eq!((ev.placement, ev.players), (Some(3), Some(32)));
    let ev = store.update_event(ev.id, &standing(Clear, Keep)).expect("cleared");
    assert_eq!((ev.placement, ev.players), (None, Some(32)));
}

#[test]
fn counts_must_be_from_one_to_the_maximum() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    for bad in [0, COUNT_MAX + 1, u32::MAX] {
        assert_eq!(
            refusal(store.update_event(ev.id, &standing(To(bad), Keep))),
            Refusal::InvalidPlacement
        );
        assert_eq!(
            refusal(store.update_event(ev.id, &standing(Keep, To(bad)))),
            Refusal::InvalidPlayers
        );
    }
    let max = store
        .update_event(ev.id, &standing(To(COUNT_MAX), To(COUNT_MAX)))
        .expect("largest");
    assert_eq!((max.placement, max.players), (Some(COUNT_MAX), Some(COUNT_MAX)));
}

#[test]
fn the_placement_cannot_be_past_the_players() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    store.update_event(ev.id, &standing(Keep, To(8))).expect("players");
    let past = |placement, players| Refusal::PlacementPastPlayers { placement, players };
    assert_eq!(refusal(store.update_event(ev.id, &standing(To(9), Keep))), past(9, 8));
    store.update_event(ev.id, &standing(To(8), Keep)).expect("placement");
    assert_eq!(
        refusal(store.update_event(ev.id, &standing(Keep, To(7)))),
        past(8, 7),
        "shrinking the field"
    );
    let now = store.event(ev.id).expect("reads");
    assert_eq!((now.placement, now.players), (Some(8), Some(8)));
    assert_eq!(past(9, 8).to_string(), "placement 9 is past the 8 players");
}
