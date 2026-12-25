/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:05:00.000000
+ Revised: 	2026/12/25 17:59:58.551874
*/

//! Properties of the exact bounds of a field as it stands (a real win distribution), on random fields.

use proptest::prelude::*;
use timtapper_standings::{Field, Race, field_outlook, outlook};

/// Splits `players` over the win groups by `weights`, then moves one player onto the tracked group `wins` (taken from
/// the largest group), so the tracked player is in the field.
fn split(players: u32, weights: &[u32], rounds: usize, wins: usize) -> Vec<u32> {
    let total: u32 = weights.iter().sum::<u32>().max(1);
    let mut counts = vec![0_u32; rounds + 1];
    for (w, weight) in weights.iter().enumerate() {
        counts[w] = weight * players / total;
    }
    let assigned: u32 = counts.iter().sum();
    counts[0] += players - assigned;
    if counts[wins] == 0 {
        let largest = (0..counts.len()).max_by_key(|w| counts[*w]).unwrap_or(0);
        counts[largest] -= 1;
        counts[wins] += 1;
    }
    counts
}

/// A random field: `players` (2 to 400) over up to 8 rounds, with `played` rounds done and the tracked player on one of
/// the win groups those rounds leave.
fn field_strategy() -> impl Strategy<Value = Field> {
    (1_usize..=8, 2_u32..=400).prop_flat_map(|(rounds, players)| {
        (0..=rounds).prop_flat_map(move |played| {
            (prop::collection::vec(0_u32..=10, played + 1), 0..=played).prop_map(move |(weights, wins)| Field {
                counts: split(players, &weights, rounds, wins),
                played,
                rounds,
                wins,
                since: None,
            })
        })
    })
}

proptest! {
    #[test]
    fn bounds_of_a_real_field_stay_within_the_players_and_best_is_never_worse_than_worst(field in field_strategy()) {
        let players: u32 = field.counts.iter().sum();
        if let Some(found) = field_outlook(&field) {
            for f in &found.finals {
                prop_assert!(f.best >= 1 && f.worst <= players, "{f:?} of {players}");
                prop_assert!(f.best <= f.worst, "{f:?}");
            }
        }
    }

    #[test]
    fn a_field_before_round_one_agrees_with_the_race_bounds(players in 2_u32..=300, rounds in 1_usize..=8) {
        let field = Field { counts: vec![players], played: 0, rounds, wins: 0, since: None };
        let race = Race { players, rounds, played: 0, wins: 0 };
        prop_assert_eq!(field_outlook(&field), outlook(race));
    }
}
