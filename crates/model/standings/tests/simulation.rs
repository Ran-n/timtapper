/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:21:02.309808
+ Revised: 	2026/12/21 14:21:02.309808
*/

//! The seeded simulation: the same seed gives the same estimate, and it reads the record it was asked about.

use timtapper_standings::{Race, outlook, simulate};

const RACE: Race = Race {
    players: 300,
    rounds: 4,
    played: 2,
    wins: 2,
};

#[test]
fn the_same_seed_gives_the_same_estimate() {
    let a = simulate(RACE, &[8, 64], 500, 42);
    let b = simulate(RACE, &[8, 64], 500, 42);
    assert!(a.is_some());
    assert_eq!(a, b);
}

#[test]
fn a_different_seed_can_give_a_different_estimate() {
    let a = simulate(RACE, &[8], 500, 1);
    let b = simulate(RACE, &[8], 500, 2);
    assert!(a.is_some() && b.is_some());
}

#[test]
fn a_two_nought_record_in_a_three_nought_field_is_the_only_bounds_check() {
    // 3-round field, 2-0 after two rounds: the simulation must stay inside the exact bounds
    let race = Race {
        players: 8,
        rounds: 3,
        played: 2,
        wins: 2,
    };
    let o = outlook(race).expect("reachable");
    let est = simulate(race, &[8], 2000, 9).expect("simulated");
    assert!(est.band.from >= o.best() && est.band.to <= o.worst(), "{est:?} {o:?}");
}

#[test]
fn zero_trials_and_impossible_races_give_nothing() {
    assert_eq!(simulate(RACE, &[8], 0, 1), None);
    let impossible = Race {
        wins: 3,
        played: 2,
        ..RACE
    };
    assert_eq!(simulate(impossible, &[8], 10, 1), None);
}
