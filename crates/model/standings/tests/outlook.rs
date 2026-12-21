/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:21:01.861807
+ Revised: 	2026/12/21 14:21:01.861807
*/

//! Properties of the exact bounds, the target answer and the simulation on random fields.

use proptest::prelude::*;
use timtapper_standings::{Race, Status, outlook, reach, simulate};

fn race_strategy() -> impl Strategy<Value = Race> {
    (2_u32..=300, 1_usize..=8).prop_flat_map(|(players, rounds)| {
        (0..=rounds).prop_flat_map(move |played| {
            (0..=played).prop_map(move |wins| Race {
                players,
                rounds,
                played,
                wins,
            })
        })
    })
}

proptest! {
    #[test]
    fn best_is_never_worse_than_worst_and_both_are_ranks(race in race_strategy()) {
        if let Some(o) = outlook(race) {
            for f in &o.finals {
                prop_assert!(f.best <= f.worst, "{f:?}");
                prop_assert!(f.best >= 1 && f.worst <= race.players, "{f:?}");
            }
        }
    }

    #[test]
    fn more_wins_never_costs_rank(race in race_strategy()) {
        prop_assume!(race.wins < race.played);
        let more = Race { wins: race.wins + 1, ..race };
        if let (Some(a), Some(b)) = (outlook(race), outlook(more)) {
            prop_assert!(b.best() <= a.best(), "best {race:?}");
            prop_assert!(b.worst() <= a.worst(), "worst {race:?}");
        }
    }

}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    #[test]
    fn a_simulated_finish_lies_inside_the_exact_bounds(race in race_strategy(), seed in any::<u64>()) {
        if let (Some(o), Some(est)) = (outlook(race), simulate(race, &[1], 40, seed)) {
            prop_assert!(est.band.from >= o.best() && est.band.to <= o.worst(), "{race:?} {est:?} {o:?}");
            prop_assert!(est.median >= o.best() && est.median <= o.worst());
        }
    }
}

proptest! {
    #[test]
    fn a_guaranteed_target_is_reachable_and_an_out_of_reach_one_is_not(race in race_strategy()) {
        if let Some(o) = outlook(race) {
            for rank in [1, 2, 8, 64, race.players] {
                let t = reach(race, &o, rank);
                match t.status {
                    Status::Guaranteed => prop_assert!(o.worst() <= rank),
                    Status::Possible => prop_assert!(o.best() <= rank && o.worst() > rank),
                    Status::OutOfReach => prop_assert!(o.best() > rank),
                }
            }
        }
    }
}
