/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:00:00.000000
+ Revised: 	2026/12/24 19:27:48.491273
*/

//! What the simulator answers for a record in a field: the exact best and worst finish still possible, the likely
//! finish (a seeded simulation), the target's status and record, and the top cut's path. Pure: no signals.

use timtapper_standings::{Estimate, Outlook, Race, Target, TopCut, outlook, reach, simulate, top_cut};

/// The simulated trials: enough for the band to settle, few enough to run in the render's time on wasm.
pub const TRIALS: u32 = 300;

/// The fewest trials worth showing a likely finish from.
const FEWEST_TRIALS: u32 = 20;

/// The most results simulated for one answer (players × rounds × trials): about half a second on a PC.
const MOST_RESULTS: u32 = 3_000_000;

/// The trials for a field of `players` over `rounds`: [`TRIALS`], fewer for a very big one, and none (`None`) when
/// even [`FEWEST_TRIALS`] would hold the screen.
fn trials_for(players: u32, rounds: usize) -> Option<u32> {
    let results = players.saturating_mul(u32::try_from(rounds).unwrap_or(u32::MAX)).max(1);
    Some((MOST_RESULTS / results).min(TRIALS)).filter(|trials| *trials >= FEWEST_TRIALS)
}

/// The seed of the simulation: the same race always shows the same likely finish.
const SEED: u64 = 0x5EED_2026;

/// Everything the simulator shows for one race.
#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    /// The exact best and worst finish of every reachable final.
    pub outlook: Outlook,
    /// The likely finish, with the target's chance; `None` for a field too big to simulate.
    pub likely: Option<Estimate>,
    /// The target's status, when there is a target.
    pub target: Option<Target>,
    /// The top cut's path from the best seed that makes the cut, when there is a cut and it can be made.
    pub path: Option<TopCut>,
}

/// The answer for `race`, with the top cut `cut` (`None`: no cut) and the `target` rank (`None`: none asked).
/// `None` when the race can't be (more rounds played than the event has, more rounds than the rules allow, or a
/// record no pairing reaches) or its field is too big to work out.
#[must_use]
pub fn assess(race: Race, cut: Option<u32>, target: Option<u32>) -> Option<Assessment> {
    let found = outlook(race)?;
    let asked: Vec<u32> = target.into_iter().collect();
    let likely = match trials_for(race.players, race.rounds) {
        Some(trials) => Some(simulate(race, &asked, trials, SEED)?),
        None => None,
    };
    let status = target.map(|rank| reach(race, &found, rank));
    let path = cut
        .filter(|size| found.best() <= *size)
        .and_then(|size| top_cut(size, found.best()));
    Some(Assessment {
        outlook: found,
        likely,
        target: status,
        path,
    })
}

#[cfg(test)]
mod tests {
    use timtapper_standings::Race;

    use super::{TRIALS, assess, trials_for};

    #[test]
    fn a_record_in_a_field_has_its_best_worst_likely_and_cut_path() {
        let race = Race {
            players: 300,
            rounds: 4,
            played: 2,
            wins: 2,
        };
        let answer = assess(race, Some(64), Some(64)).expect("a race");
        assert!(answer.outlook.best() <= answer.outlook.worst());
        assert!(answer.target.is_some());
        assert_eq!(
            answer.path.map(|p| p.rounds),
            Some(6),
            "a 64-player cut is 6 rounds from the best seed"
        );
    }

    #[test]
    fn a_big_field_gets_fewer_trials_and_a_huge_one_none() {
        assert_eq!(trials_for(512, 9), Some(TRIALS));
        assert!(trials_for(2048, 11).is_some_and(|n| n < TRIALS));
        assert_eq!(trials_for(100_000, 10), None);
    }

    #[test]
    fn a_race_with_more_rounds_played_than_the_event_has_no_answer() {
        let race = Race {
            players: 300,
            rounds: 4,
            played: 5,
            wins: 2,
        };
        assert_eq!(assess(race, None, None), None);
    }
}
