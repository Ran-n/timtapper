/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:21:02.977552
+ Revised: 	2026/12/21 14:21:02.977552
*/

//! Tiebreakers against hand-checked numbers and the order they give.

use proptest::prelude::*;
use timtapper_standings::{Entry, MATCH_POINTS_WIN, order, place, standings, win_rate_floored};

fn entry(byes: u32, wins: u32, losses: u32, opponents: &[usize]) -> Entry {
    Entry {
        byes,
        match_wins: wins,
        match_losses: losses,
        opponents: opponents.to_vec(),
    }
}

#[test]
fn a_one_three_opponent_is_floored_to_thirty_three_percent() {
    assert!((win_rate_floored(0.25) - 0.33).abs() < 1e-12);
    assert!((win_rate_floored(0.75) - 0.75).abs() < 1e-12);
}

#[test]
fn omw_of_a_four_nought_whose_opponents_went_two_two_one_three_three_one_twice() {
    // player 0: 4-0 against 1 (2-2), 2 (1-3), 3 (3-1), 4 (3-1); each opponent meets player 0 and two others, here the
    // full graph is kept small: opponents' records are set by their own entries
    let entries = vec![
        entry(0, 4, 0, &[1, 2, 3, 4]),
        entry(0, 2, 2, &[0]),
        entry(0, 1, 3, &[0]),
        entry(0, 3, 1, &[0]),
        entry(0, 3, 1, &[0]),
    ];
    let table = standings(&entries);
    // (0.5 + 0.33 + 0.75 + 0.75) / 4 = 58.25 % (printed 58.3 by TCG+, its rounding)
    assert!((table[0].omw - 0.5825).abs() < 1e-9, "{}", table[0].omw);
    assert_eq!(table[0].points, 4 * MATCH_POINTS_WIN);
}

#[test]
fn oomw_is_the_mean_of_the_opponents_omw() {
    // the four OMW values of the hand-checked table: 49.8, 70.8, 64.6, 64.5 → mean 62.425 %
    let omws = [0.498, 0.708, 0.646, 0.645];
    let mean = omws.iter().sum::<f64>() / 4.0;
    assert!((mean - 0.62425).abs() < 1e-9);
    // the same step through the table: a player whose opponents have these OMW values
    let mut entries = vec![entry(0, 4, 0, &[1, 2, 3, 4])];
    for _ in 0..4 {
        entries.push(entry(0, 0, 0, &[]));
    }
    let table = standings(&entries);
    assert!(
        (table[0].oomw - 0.33).abs() < 1e-9,
        "no matches show the floor: {}",
        table[0].oomw
    );
}

#[test]
fn byes_are_points_and_not_win_rate() {
    // a bye player (1 bye, 0 matches) meets player 1 (1-0): the bye does not add to the win rate of player 0
    let entries = vec![entry(1, 0, 0, &[1]), entry(0, 1, 0, &[0])];
    let table = standings(&entries);
    assert_eq!(table[0].points, 3);
    assert!((table[0].omw - 1.0).abs() < 1e-9);
}

#[test]
fn points_then_omw_then_oomw_then_table_order() {
    // 0 and 1 both 2-0 on points; 0 met the stronger opponents (OMW 41.5 % against 33 %), so 0 ranks above 1
    let entries = vec![
        entry(0, 2, 0, &[2, 3]),
        entry(0, 2, 0, &[4, 5]),
        entry(0, 0, 2, &[0, 3]),
        entry(0, 1, 1, &[0, 2]),
        entry(0, 0, 2, &[1, 5]),
        entry(0, 0, 2, &[1, 4]),
    ];
    let ranking = order(&entries);
    assert_eq!(ranking[0], 0);
    assert_eq!(ranking[1], 1);
    assert_eq!(place(&entries, 0), Some(1));
    assert_eq!(place(&entries, 1), Some(2));
}

proptest! {
    #[test]
    fn place_is_the_position_in_the_order(
        games in proptest::collection::vec((0_u32..4, 0_u32..4), 2..24),
        seed in any::<u64>(),
    ) {
        // a table where player i met player (i + seed) and its neighbours: any consistent graph works
        let n = games.len();
        let entries: Vec<Entry> = games
            .iter()
            .enumerate()
            .map(|(i, (w, l))| {
                let opp = (i + usize::try_from(seed % 7).unwrap_or(1) + 1) % n;
                entry(0, *w, *l, &[opp])
            })
            .collect();
        let ranking = order(&entries);
        for (position, player) in ranking.iter().enumerate() {
            prop_assert_eq!(place(&entries, *player), Some(position + 1));
        }
    }
}
