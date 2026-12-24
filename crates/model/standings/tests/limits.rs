/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:20:24.410651
+ Revised: 	2026/12/24 19:27:26.185633
*/

//! The search's limit: every field of the rules' table gets its exact bounds from any record, and a field too big for
//! it gets no answer instead of holding the screen.

use timtapper_standings::{Race, format_for, outlook};

/// The sizes of the rules' table that take the most states (measured over all of them), and each row's edges.
const SIZES: [u32; 12] = [8, 9, 64, 65, 694, 890, 1024, 1025, 1173, 1208, 1257, 2048];

#[test]
fn every_field_of_the_rules_table_has_an_answer_before_its_first_round() {
    for players in SIZES {
        let rounds = format_for(players).expect("a row of the table").rounds;
        // nothing played keeps every state, so any record of the same field needs fewer
        let race = Race {
            players,
            rounds,
            played: 0,
            wins: 0,
        };
        assert!(outlook(race).is_some(), "{players} players over {rounds} rounds");
    }
}

/// The answers of the search that kept every group of the whole field (before 2.8.0), which this one replaced.
#[test]
fn a_big_field_keeps_the_answers_of_the_search_over_every_group() {
    let race = Race {
        players: 890,
        rounds: 10,
        played: 6,
        wins: 4,
    };
    let found = outlook(race).expect("an answer");
    let ranks: Vec<_> = found.finals.iter().map(|f| (f.wins, f.best, f.worst)).collect();
    assert_eq!(
        ranks,
        [(4, 553, 739), (5, 335, 556), (6, 152, 338), (7, 48, 155), (8, 9, 50)]
    );
}

#[test]
fn a_field_too_big_to_search_has_no_answer() {
    let race = Race {
        players: 99_999,
        rounds: 20,
        played: 0,
        wins: 0,
    };
    assert_eq!(outlook(race), None);
}
