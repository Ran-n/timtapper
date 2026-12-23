/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:31:27.827480
+ Revised: 	2026/12/23 03:08:14.647654
*/

//! Linking a TCG+ event to a hand-made one that is probably the same (items 48 and 49): which hand-made events a TCG+
//! event may be (ranked), and what the link would change (the results that differ, the rounds it adds). Pure.

use timtapper_events::{Event, GameResult, ImportedEvent, ImportedRound, Kind, fold};

/// One change a link makes that the person should see before it is made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkChange {
    /// A round whose result differs: TCG+'s result is used.
    Result {
        /// The round's number.
        round_no: u32,
        /// The result the hand-made round has.
        yours: GameResult,
        /// The result TCG+ gives.
        theirs: GameResult,
    },
    /// A round TCG+ has and the hand-made event lacks: it is added.
    Added {
        /// The round's number.
        round_no: u32,
    },
}

/// Whether the hand-made `event` names or notes the TCG+ event's name or store (folded): the first sign it is the same.
fn names_it(event: &Event, incoming: &ImportedEvent) -> bool {
    let name = fold(&event.name);
    let notes = fold(&event.notes);
    [incoming.name.as_str(), incoming.store.as_str()]
        .iter()
        .map(|word| fold(word))
        .filter(|word| !word.is_empty())
        .any(|word| name.contains(&word) || notes.contains(&word))
}

/// The hand-made events of the same day that `incoming` may be, best first: those whose name or notes name the TCG+
/// event's name or store, then by how close their round count is to TCG+'s; ties keep the store's order. Events of
/// another day are not candidates (the caller passes only the day's events, but a stray one is dropped here too).
#[must_use]
pub fn rank_candidates(incoming: &ImportedEvent, same_day: &[Event]) -> Vec<Event> {
    let mut ranked: Vec<(bool, usize, &Event)> = same_day
        .iter()
        .filter(|event| event.date == incoming.date && event.tcg_plus_event_id.is_none())
        .map(|event| {
            let distance = event.rounds.len().abs_diff(incoming.rounds.len());
            (names_it(event, incoming), distance, event)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.into_iter().map(|(_, _, event)| event.clone()).collect()
}

/// The result TCG+ gives a round: won or lost once enough of its games are won or lost, a bye always won.
fn gathered_result(round: &ImportedRound) -> Option<GameResult> {
    if round.kind == Kind::Bye {
        return Some(GameResult::Win);
    }
    let to_win = usize::from(round.best_of / 2 + 1);
    let count = |result: GameResult| round.games.iter().filter(|g| g.result == Some(result)).count();
    if count(GameResult::Win) >= to_win {
        Some(GameResult::Win)
    } else if count(GameResult::Loss) >= to_win {
        Some(GameResult::Loss)
    } else {
        None
    }
}

/// What linking `incoming` into `event` changes: a round whose result differs (the person's and TCG+'s both given),
/// and each TCG+ round `event` lacks.
#[must_use]
pub fn link_changes(event: &Event, incoming: &ImportedEvent) -> Vec<LinkChange> {
    let mut changes = Vec::new();
    for round in &incoming.rounds {
        match event.rounds.iter().find(|r| r.round_no == round.round_no) {
            None => changes.push(LinkChange::Added {
                round_no: round.round_no,
            }),
            Some(stored) => {
                if let (Some(yours), Some(theirs)) = (stored.result(), gathered_result(round))
                    && yours != theirs
                {
                    changes.push(LinkChange::Result {
                        round_no: round.round_no,
                        yours,
                        theirs,
                    });
                }
            }
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use timtapper_events::{Event, EventType, Game, GameResult, ImportedEvent, Kind, Round, Source};

    use super::{LinkChange, link_changes, rank_candidates};

    fn event(id: i64, name: &str, date: &str, rounds: u32) -> Event {
        Event {
            id,
            name: name.into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: date.into(),
            leader: None,
            notes: String::new(),
            store: String::new(),
            rounds: (1..=rounds).map(|round_no| round(round_no, None)).collect(),
            placement: None,
            players: None,
            dropped: false,
            finished: false,
            set_code: None,
            source: Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: BTreeSet::new(),
        }
    }

    fn round(round_no: u32, result: Option<GameResult>) -> Round {
        Round {
            round_no,
            kind: Kind::Swiss,
            opponent: None,
            best_of: 1,
            notes: String::new(),
            games: vec![Game {
                game_no: 1,
                result,
                ..Game::default()
            }],
            source: Source::Manual,
            table_no: None,
            opponent_name: None,
            opponent_member: None,
            user_set: BTreeSet::new(),
        }
    }

    fn incoming(name: &str, store: &str, rounds: Vec<(u32, GameResult)>) -> ImportedEvent {
        ImportedEvent {
            tcg_plus_event_id: 7,
            refreshed_at: "2026-12-20 10:00:00".into(),
            name: name.into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-12-20".into(),
            leader: None,
            notes: String::new(),
            store: store.into(),
            place: None,
            placement: None,
            players: None,
            dropped: false,
            finished: true,
            set_code: None,
            rounds: rounds
                .into_iter()
                .map(|(round_no, result)| timtapper_events::ImportedRound {
                    round_no,
                    kind: Kind::Swiss,
                    opponent: None,
                    best_of: 1,
                    games: vec![Game {
                        game_no: 1,
                        result: Some(result),
                        ..Game::default()
                    }],
                    table_no: None,
                    opponent_name: None,
                    opponent_member: None,
                })
                .collect(),
        }
    }

    #[test]
    fn only_events_of_the_same_day_without_a_tcg_plus_id_are_candidates() {
        let mut stored = event(3, "Locals", "2026-12-20", 2);
        stored.tcg_plus_event_id = Some(99);
        let other_day = event(2, "Locals", "2026-12-19", 2);
        let same_day = event(1, "Locals", "2026-12-20", 2);
        let ranked = rank_candidates(&incoming("Locals", "", vec![]), &[stored, other_day, same_day]);
        assert_eq!(ranked.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1]);
    }

    #[test]
    fn a_name_or_store_match_ranks_first_then_the_closest_round_count() {
        let far = event(1, "Monday pizza", "2026-12-20", 6);
        let named = event(2, "Treasure Cup at Dragon Store", "2026-12-20", 5);
        let close = event(3, "Pizza night", "2026-12-20", 3);
        let found = incoming(
            "Treasure Cup",
            "Dragon Store",
            (1..=3).map(|n| (n, GameResult::Win)).collect(),
        );
        let ranked = rank_candidates(&found, &[far, close, named]);
        assert_eq!(ranked.iter().map(|e| e.id).collect::<Vec<_>>(), vec![2, 3, 1]);
    }

    #[test]
    fn a_match_in_the_notes_counts_as_a_name_match() {
        let mut noted = event(1, "Locals", "2026-12-20", 1);
        noted.notes = "Played at dragon store".into();
        let plain = event(2, "Locals", "2026-12-20", 1);
        let ranked = rank_candidates(&incoming("Treasure Cup", "Dragon Store", vec![]), &[plain, noted]);
        assert_eq!(ranked[0].id, 1);
    }

    #[test]
    fn a_differing_result_and_an_added_round_are_the_changes() {
        let stored = event(1, "Locals", "2026-12-20", 2);
        let mut stored = stored;
        stored.rounds[0].games[0].result = Some(GameResult::Loss);
        let found = incoming(
            "Locals",
            "",
            vec![(1, GameResult::Win), (2, GameResult::Win), (3, GameResult::Loss)],
        );
        let changes = link_changes(&stored, &found);
        assert_eq!(
            changes,
            vec![
                LinkChange::Result {
                    round_no: 1,
                    yours: GameResult::Loss,
                    theirs: GameResult::Win,
                },
                LinkChange::Added { round_no: 3 },
            ]
        );
    }

    #[test]
    fn nothing_differs_when_the_results_agree_and_no_round_is_missing() {
        let stored = event(1, "Locals", "2026-12-20", 1);
        let found = incoming("Locals", "", vec![(1, GameResult::Win)]);
        assert!(link_changes(&stored, &found).is_empty());
    }
}
