/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:21:03.802798
+ Revised: 	2026/12/26 02:25:14.340694
*/

//! Native timings of the bounds and the simulation at real field sizes (printed, not asserted; run with
//! `cargo test --release -p timtapper-standings --test timing -- --ignored --nocapture`).

use std::time::Instant;

use timtapper_standings::{Ask, Race, outlook, simulate};

#[test]
#[ignore = "timing only, run in release"]
fn bounds_and_simulation_at_real_sizes() {
    for (players, rounds, played, wins) in [
        (300, 4, 2, 2),
        (1280, 10, 6, 4),
        (2047, 11, 0, 0),
        (2048, 11, 8, 6),
        (9999, 18, 18, 9),
        (31, 20, 0, 0),
        // an odd field's only winless player must get the bye, so nearly every draw is thrown away
        (257, 9, 8, 0),
        (1025, 11, 10, 0),
        (100_000, 10, 0, 0),
    ] {
        let race = Race {
            players,
            rounds,
            played,
            wins,
        };
        let start = Instant::now();
        let bounds = outlook(race);
        let bounds_time = start.elapsed();
        let start = Instant::now();
        let sim = simulate(
            &Ask {
                race,
                table: None,
                chances: Vec::new(),
            },
            7,
        );
        let sim_time = start.elapsed();
        println!(
            "{players} players, {rounds} rounds, {wins} of {played}: bounds {bounds_time:?} ({} finals), {:?} trials {sim_time:?}",
            bounds.map_or(0, |o| o.finals.len()),
            sim.map(|e| e.trials())
        );
    }
}
