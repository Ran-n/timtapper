/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:21:01.197032
+ Revised: 	2026/12/21 14:21:01.197032
*/

//! The exact bounds against brute force: every pairing the Swiss rules allow, player by player, and every result.
//!
//! The oracle works on players, not on counts, so it checks the count model (`pairing`) and the forward search
//! (`bounds`) together: for each small field, each round count, and each record of the tracked player, the best and
//! worst rank of every reachable final must equal the brute force's.

use std::collections::BTreeSet;

use timtapper_standings::{Race, outlook};

/// Every win vector one round on from `before`: each allowed pairing (the bye in the lowest group, then the groups
/// from the top, a pair-down only as a group's last player) and each result.
fn rounds_on(before: &[usize]) -> BTreeSet<Vec<usize>> {
    let mut out = BTreeSet::new();
    let all: Vec<usize> = (0..before.len()).collect();
    if before.len() % 2 == 1 {
        let low = before.iter().copied().min().unwrap_or(0);
        for bye in all.iter().copied().filter(|p| before[*p] == low) {
            let mut after = before.to_vec();
            after[bye] += 1;
            let rest: Vec<usize> = all.iter().copied().filter(|p| *p != bye).collect();
            pair_all(before, &rest, &after, &mut out);
        }
    } else {
        pair_all(before, &all, before, &mut out);
    }
    out
}

/// Pairs the `unmatched` players (the first of the highest group with a partner of its group, or of the next group
/// down when it is the group's last), each pair with both results.
fn pair_all(before: &[usize], unmatched: &[usize], after: &[usize], out: &mut BTreeSet<Vec<usize>>) {
    let Some(x) = unmatched
        .iter()
        .copied()
        .max_by_key(|p| (before[*p], std::cmp::Reverse(*p)))
    else {
        out.insert(after.to_vec());
        return;
    };
    let group = before[x];
    let same: Vec<usize> = unmatched
        .iter()
        .copied()
        .filter(|p| *p != x && before[*p] == group)
        .collect();
    let partners = if same.is_empty() {
        let Some(lower) = unmatched.iter().map(|p| before[*p]).filter(|w| *w < group).max() else {
            return;
        };
        unmatched.iter().copied().filter(|p| before[*p] == lower).collect()
    } else {
        same
    };
    for y in partners {
        let rest: Vec<usize> = unmatched.iter().copied().filter(|p| *p != x && *p != y).collect();
        for winner in [x, y] {
            let mut next = after.to_vec();
            next[winner] += 1;
            pair_all(before, &rest, &next, out);
        }
    }
}

/// Every final win vector of the field (`players`, `rounds`) where player 0 has `wins` after `played` rounds.
fn finals(players: usize, race: Race) -> BTreeSet<Vec<usize>> {
    let mut states = BTreeSet::from([vec![0; players]]);
    for round in 0..race.rounds {
        if round == race.played {
            states.retain(|s| s[0] == race.wins);
        }
        states = states.iter().flat_map(|s| rounds_on(s)).collect();
    }
    if race.played == race.rounds {
        states.retain(|s| s[0] == race.wins);
    }
    states
}

/// The brute-force (wins, best, worst) for every reachable final of player 0.
fn brute(players: usize, race: Race) -> Vec<(usize, u32, u32)> {
    let mut best: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    let mut worst: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    for state in finals(players, race) {
        let mine = state[0];
        let above = state[1..].iter().filter(|w| **w > mine).count();
        let at_or_above = state[1..].iter().filter(|w| **w >= mine).count();
        let b = best.entry(mine).or_insert(above);
        *b = (*b).min(above);
        let w = worst.entry(mine).or_insert(at_or_above);
        *w = (*w).max(at_or_above);
    }
    best.iter()
        .map(|(wins, b)| {
            (
                *wins,
                u32::try_from(*b + 1).unwrap_or(0),
                u32::try_from(worst[wins] + 1).unwrap_or(0),
            )
        })
        .collect()
}

fn exact(players: usize, race: Race) -> Vec<(usize, u32, u32)> {
    let Some(outlook) = outlook(Race {
        players: u32::try_from(players).unwrap_or(0),
        ..race
    }) else {
        return Vec::new();
    };
    outlook.finals.iter().map(|f| (f.wins, f.best, f.worst)).collect()
}

#[test]
fn the_bounds_match_brute_force_for_every_small_field() {
    for players in 2..=8 {
        for race in small_races() {
            let expected = brute(players, race);
            assert_eq!(
                exact(players, race),
                expected,
                "players {players}, rounds {}, record {}-{} after {}",
                race.rounds,
                race.wins,
                race.played - race.wins,
                race.played
            );
        }
    }
}

/// Every record of a field of up to 3 rounds, with the field size left at 0 (filled in per field).
fn small_races() -> impl Iterator<Item = Race> {
    (1..=3_usize).flat_map(|rounds| {
        (0..=rounds).flat_map(move |played| {
            (0..=played).map(move |wins| Race {
                players: 0,
                rounds,
                played,
                wins,
            })
        })
    })
}

#[test]
fn the_brute_force_is_not_vacuous() {
    // 4 players, 3 rounds, nothing played: a player who wins all three finishes first
    let finals = exact(
        4,
        Race {
            players: 4,
            rounds: 3,
            played: 0,
            wins: 0,
        },
    );
    assert_eq!(finals.len(), 4, "every final 0..=3 is reachable: {finals:?}");
    assert_eq!(finals[3], (3, 1, 1), "3-0 is first");
    assert_eq!(finals[0], (0, 4, 4), "0-3 is last");
}
