/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:16.700310
+ Revised: 	2026/12/21 15:24:54.190450
*/

//! The standings table as stored: positions, ranks, percentages from fractions, hidden names, the own row.

use timtapper_tcg_import::standings_of;

use crate::helpers::{own, row, running};

#[test]
fn the_rows_keep_tcg_plus_order_with_positions_and_the_own_row_flagged() {
    let rows = standings_of(&[row(1), own(2), row(2)]);
    let positions: Vec<u32> = rows.iter().map(|r| r.position).collect();
    assert_eq!(positions, [1, 2, 3]);
    assert_eq!(
        rows.iter().map(|r| r.rank).collect::<Vec<_>>(),
        [1, 2, 2],
        "a shared rank is kept"
    );
    assert!(rows[1].is_self && !rows[0].is_self);
}

#[test]
fn the_rates_are_percentages_with_one_decimal_and_ogw_is_the_game_rate() {
    let rows = standings_of(&[own(1)]);
    assert_eq!(rows[0].omw, Some(58.3));
    assert_eq!(rows[0].ogw, Some(56.3));
    assert_eq!(rows[0].oomw, Some(62.4));
}

#[test]
fn a_hidden_name_is_empty_and_a_rank_of_zero_or_none_is_the_position() {
    let mut hidden = row(0);
    hidden.name = None;
    hidden.member = None;
    let mut unranked = row(1);
    unranked.rank = None;
    let rows = standings_of(&[hidden, unranked]);
    assert_eq!(rows[0].player_name, "");
    assert_eq!(rows[0].rank, 1);
    assert_eq!(rows[1].rank, 2);
    assert_eq!(rows[1].member, Some("0000000001".into()));
}

#[test]
fn a_running_event_gives_no_standings_table_when_it_has_none() {
    assert!(standings_of(&[]).is_empty());
    assert!(running(1).standings.is_empty());
}
