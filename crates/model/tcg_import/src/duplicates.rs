/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 01:59:45.758212
+ Revised: 	2026/12/23 02:35:11.085771
*/

//! Possible duplicates (item 49): an event imported from TCG+ and a hand-made event of the same day, which may be the same
//! event made twice (2.6.0 and before). The pairs the person said are not the same are remembered as text in settings.
//! Pure: the events come in, the pairs go out.

use std::collections::BTreeSet;

use timtapper_events::Event;

/// The separator between the two ids of a pair in the stored text, and between pairs.
const PAIR_SEP: char = ':';
const PAIRS_SEP: char = ',';

/// The possible duplicates among `events`: each pair is `(imported event id, hand-made event id)`, of the same day, in
/// id order, leaving out the pairs the person said are not the same.
#[must_use]
pub fn possible_duplicates(events: &[Event], not_same: &BTreeSet<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut pairs = Vec::new();
    for imported in events.iter().filter(|event| event.tcg_plus_event_id.is_some()) {
        for manual in events
            .iter()
            .filter(|event| event.tcg_plus_event_id.is_none() && event.date == imported.date)
        {
            let pair = (imported.id, manual.id);
            if !not_same.contains(&pair) {
                pairs.push(pair);
            }
        }
    }
    pairs.sort_unstable();
    pairs
}

/// Whether event `id` is one half of a possible duplicate (the tag shows on both cards).
#[must_use]
pub fn is_duplicate_half(pairs: &[(i64, i64)], id: i64) -> bool {
    pairs.iter().any(|(imported, manual)| *imported == id || *manual == id)
}

/// The pairs as the settings keep them: `imported:manual,...`, in order.
#[must_use]
pub fn encode_pairs(pairs: &BTreeSet<(i64, i64)>) -> String {
    pairs
        .iter()
        .map(|(a, b)| format!("{a}{PAIR_SEP}{b}"))
        .collect::<Vec<_>>()
        .join(&PAIRS_SEP.to_string())
}

/// The pairs a stored text holds; anything that isn't a pair is left out (a text the app can't read counts as none).
#[must_use]
pub fn decode_pairs(text: &str) -> BTreeSet<(i64, i64)> {
    text.split(PAIRS_SEP)
        .filter_map(|pair| {
            let (a, b) = pair.split_once(PAIR_SEP)?;
            Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use timtapper_events::{Event, EventType, Source};

    use super::{decode_pairs, encode_pairs, is_duplicate_half, possible_duplicates};

    fn event(id: i64, date: &str, tcg: Option<i64>) -> Event {
        Event {
            id,
            name: format!("event {id}"),
            event_type: EventType::from_key("locals").expect("a type"),
            date: date.into(),
            leader: None,
            notes: String::new(),
            store: String::new(),
            rounds: Vec::new(),
            placement: None,
            players: None,
            dropped: false,
            finished: false,
            set_code: None,
            source: if tcg.is_some() { Source::TcgPlus } else { Source::Manual },
            tcg_plus_event_id: tcg,
            refreshed_at: None,
            user_set: BTreeSet::new(),
        }
    }

    #[test]
    fn an_imported_and_a_hand_made_event_of_the_same_day_are_a_possible_pair() {
        let events = [
            event(1, "2026-12-20", Some(900)),
            event(2, "2026-12-20", None),
            event(3, "2026-12-19", None),
        ];
        assert_eq!(possible_duplicates(&events, &BTreeSet::new()), vec![(1, 2)]);
    }

    #[test]
    fn two_imported_or_two_hand_made_events_are_not_a_pair() {
        let events = [
            event(1, "2026-12-20", Some(900)),
            event(2, "2026-12-20", Some(901)),
            event(3, "2026-12-20", None),
        ];
        assert_eq!(possible_duplicates(&events, &BTreeSet::new()), vec![(1, 3), (2, 3)]);
    }

    #[test]
    fn a_pair_said_not_to_be_the_same_is_left_out() {
        let events = [event(1, "2026-12-20", Some(900)), event(2, "2026-12-20", None)];
        let not_same = BTreeSet::from([(1, 2)]);
        assert!(possible_duplicates(&events, &not_same).is_empty());
    }

    #[test]
    fn both_halves_of_a_pair_carry_the_tag() {
        let pairs = [(1, 2)];
        assert!(is_duplicate_half(&pairs, 1));
        assert!(is_duplicate_half(&pairs, 2));
        assert!(!is_duplicate_half(&pairs, 3));
    }

    #[test]
    fn remembered_pairs_round_trip_and_a_bad_text_reads_as_none() {
        let pairs = BTreeSet::from([(1, 2), (7, 9)]);
        assert_eq!(decode_pairs(&encode_pairs(&pairs)), pairs);
        assert!(decode_pairs("x:y,3,:").is_empty());
        assert!(decode_pairs("").is_empty());
    }
}
