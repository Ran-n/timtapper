/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:21:02.309808
+ Revised: 	2026/12/26 02:25:14.269281
*/

//! The seeded simulation against cases whose answer is known: a coin per round, a sure winner, a field small enough to
//! count by hand, and a real standings table.

use proptest::prelude::*;
use timtapper_standings::{
    Ask, Estimate, Field, Race, Seat, Simulation, Status, Table, field_outlook, outlook, reach, simulate, tops,
};

fn fresh(race: Race, chances: &[f64]) -> Ask {
    Ask {
        race,
        table: None,
        chances: chances.to_vec(),
    }
}

const fn race(players: u32, rounds: usize, played: usize, wins: usize) -> Race {
    Race {
        players,
        rounds,
        played,
        wins,
    }
}

fn run(ask: &Ask) -> Estimate {
    simulate(ask, 42).expect("simulated")
}

fn near(estimate: f64, exact: f64) -> bool {
    (estimate - exact).abs() < 0.07 // three standard deviations of 500 trials
}

#[test]
fn the_same_seed_gives_the_same_estimate_and_another_one_another() {
    let ask = fresh(race(300, 9, 4, 3), &[0.6]);
    assert_eq!(simulate(&ask, 42), simulate(&ask, 42));
    assert_ne!(simulate(&ask, 42), simulate(&ask, 43));
}

#[test]
fn winning_a_power_of_two_field_takes_every_round() {
    // 8 players, 3 rounds: only the 3-0 is first, so the chance is that of winning each round
    let first = |p: f64| run(&fresh(race(8, 3, 0, 0), &[p])).chance(1);
    assert!(near(first(0.5), 0.125), "{}", first(0.5));
    assert!(near(first(0.8), 0.512), "{}", first(0.8));
    assert!((first(1.0) - 1.0).abs() < f64::EPSILON);
    assert!(first(0.0).abs() < f64::EPSILON);
}

#[test]
fn each_round_to_come_has_its_own_chance() {
    // 2-0 of 3 in an 8-player field: first when the last round is won
    let ask = fresh(race(8, 3, 2, 2), &[0.25]);
    assert!(near(run(&ask).chance(1), 0.25));
    // 1-0 of 3: the next round is even, the one after it (and every later one) is sure
    let ask = fresh(race(8, 3, 1, 1), &[0.5, 1.0]);
    assert!(near(run(&ask).chance(1), 0.5));
}

#[test]
fn a_better_win_rate_never_lowers_a_chance() {
    let chance = |p: f64, top: u32| run(&fresh(race(128, 7, 3, 2), &[p])).chance(top);
    for top in tops(128) {
        assert!(chance(0.4, top) <= chance(0.6, top) + 0.03, "top {top}");
        assert!(chance(0.6, top) <= chance(0.8, top) + 0.03, "top {top}");
    }
}

/// Eight players after two of three rounds: two on 2-0, four on 1-1, two on 0-2.
fn table(own: Seat, others: &[(usize, f64)]) -> Table {
    Table {
        round: 2,
        own,
        others: others
            .iter()
            .map(|(wins, omw)| Seat {
                wins: *wins,
                omw: Some(*omw),
            })
            .collect(),
    }
}

#[test]
fn a_table_is_played_on_from_its_records_and_its_opponents_win_rates() {
    let others = [(2, 0.4), (1, 0.6), (1, 0.6), (1, 0.6), (0, 0.5), (0, 0.5)];
    let own = |omw| Seat {
        wins: 1,
        omw: Some(omw),
    };
    let ask = |omw| {
        let mut others = others.to_vec();
        others.push((2, 0.4));
        others.remove(3);
        Ask {
            race: race(8, 3, 2, 1),
            table: Some(table(own(omw), &others)),
            chances: vec![1.0],
        }
    };
    // a win makes 2-1: one player is 3-0, and the other 2-0 and 1-1 players who end on 2-1 are told apart by the
    // opponents' win rates
    let (strong, weak) = (run(&ask(1.0)), run(&ask(0.34)));
    assert!((strong.chance(2) - 1.0).abs() < f64::EPSILON, "{}", strong.chance(2));
    assert!(weak.chance(2) < 0.1, "{}", weak.chance(2));
    assert!((weak.chance(4) - 1.0).abs() < f64::EPSILON, "{}", weak.chance(4));
}

#[test]
fn a_result_newer_than_the_table_is_held() {
    // the table is of round 2, and the third (last) round is already won: 2-0 becomes 3-0, first for sure
    let others = [(2, 0.5), (1, 0.6), (1, 0.6), (1, 0.6), (1, 0.6), (0, 0.5), (0, 0.5)];
    let own = Seat {
        wins: 2,
        omw: Some(0.5),
    };
    let ask = Ask {
        race: race(8, 3, 3, 3),
        table: Some(table(own, &others)),
        chances: Vec::new(),
    };
    assert!((run(&ask).chance(1) - 1.0).abs() < f64::EPSILON);
    let field = Field {
        counts: vec![2, 4, 2],
        played: 2,
        rounds: 3,
        wins: 2,
        since: Some((3, 3)),
    };
    let found = field_outlook(&field).expect("a field");
    assert_eq!((found.best(), found.worst()), (1, 1), "{found:?}");
}

#[test]
fn what_cannot_be_gives_nothing() {
    assert_eq!(
        simulate(&fresh(race(300, 4, 2, 3), &[]), 1),
        None,
        "more wins than rounds"
    );
    assert_eq!(
        simulate(&fresh(race(100_000, 10, 0, 0), &[]), 1),
        None,
        "too big for useful trials"
    );
    let own = Seat { wins: 2, omw: None };
    let behind = Ask {
        race: race(2, 3, 2, 1),
        table: Some(table(own, &[(0, 0.5)])),
        chances: Vec::new(),
    };
    assert_eq!(simulate(&behind, 1), None, "the table has more wins than the record");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// The chance of a top never contradicts the exact answer: all of it when guaranteed, none when out of reach.
    #[test]
    fn a_chance_agrees_with_what_is_exact(
        weights in prop::collection::vec(1_usize..=9, 4), wins in 0_usize..=3, p in 0.0_f64..=1.0, seed in any::<u64>(),
    ) {
        let others: Vec<Seat> = weights
            .iter()
            .enumerate()
            .flat_map(|(w, n)| std::iter::repeat_n(Seat { wins: w, omw: Some(0.5) }, *n))
            .collect();
        let players = u32::try_from(others.len() + 1).expect("few");
        let mut counts: Vec<u32> = weights.iter().map(|n| u32::try_from(*n).expect("few")).collect();
        counts[wins] += 1;
        let race = race(players, 5, 3, wins);
        let field = Field { counts, played: 3, rounds: 5, wins, since: None };
        let ask = Ask { race, table: Some(Table { round: 3, own: Seat { wins, omw: Some(0.5) }, others }), chances: vec![p] };
        let exact = field_outlook(&field).expect("a field");
        let estimate = simulate(&ask, seed).expect("simulated");
        for top in tops(players) {
            match reach(race, &exact, top).status {
                Status::Guaranteed => prop_assert!((estimate.chance(top) - 1.0).abs() < f64::EPSILON),
                Status::OutOfReach => prop_assert!(estimate.chance(top).abs() < f64::EPSILON),
                Status::Possible => {}
            }
        }
    }
}

#[test]
fn a_known_field_has_its_known_ranges() {
    // 64 players, 6 rounds: one 6-0, six 5-1, fifteen 4-2 (the binomial counts), so 5-1 ends #2 to #7
    let found = outlook(race(64, 6, 0, 0)).expect("a field");
    let range = |wins| found.at(wins).map(|f| (f.best, f.worst));
    assert_eq!(range(6), Some((1, 1)));
    assert_eq!(range(5), Some((2, 7)));
    assert_eq!(range(4), Some((8, 22)));
}

#[test]
fn a_table_of_round_1_says_what_a_field_from_scratch_says() {
    // round 1 tells nothing new about 32 players: 16 on 1-0 who met a 0-1 (the floor), 16 on 0-1 who met a 1-0
    let (winner, loser) = (
        Seat {
            wins: 1,
            omw: Some(0.33),
        },
        Seat {
            wins: 0,
            omw: Some(1.0),
        },
    );
    for (own, wins) in [(winner, 1), (loser, 0)] {
        let mut others = vec![winner; 16 - wins];
        others.resize(31, loser);
        let race = race(32, 5, 1, wins);
        let from_table = run(&Ask {
            race,
            table: Some(Table { round: 1, own, others }),
            chances: vec![0.5],
        });
        let from_scratch = run(&fresh(race, &[0.5]));
        for top in tops(32) {
            let (a, b) = (from_table.chance(top), from_scratch.chance(top));
            assert!(
                (a - b).abs() < 0.09,
                "{wins}-{} top {top}: {a} from the table, {b} from scratch",
                1 - wins
            );
        }
    }
}

#[test]
fn a_record_hard_to_draw_stops_at_its_budget() {
    // the only winless player of an odd field must get the bye, so nearly every draw is thrown away
    for (players, rounds) in [(257, 9), (1025, 11)] {
        let ask = fresh(race(players, rounds, rounds - 1, 0), &[]);
        let mut simulation = Simulation::new(&ask, 7).expect("a simulation");
        let mut steps = 1;
        while simulation.step().unwrap_or(false) {
            steps += 1;
        }
        assert!(
            steps <= 126,
            "{players} players: {steps} steps of 40,000 results, of 5 million in all"
        );
    }
}

#[test]
fn players_tied_on_everything_share_the_places_evenly() {
    // one round, won: 16 of 32 are 1-0, each over a 0-1, with nothing to tell them apart
    let ask = fresh(race(32, 1, 1, 1), &[]);
    let estimate = run(&ask);
    assert!(near(estimate.chance(8), 0.5), "{}", estimate.chance(8));
    assert!(near(estimate.chance(1), 1.0 / 16.0), "{}", estimate.chance(1));
}
