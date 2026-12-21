/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.867933
+ Revised: 	2026/12/21 13:49:42.867933
*/

//! The player's rounds, the standings and their tiebreakers, read from anonymised answers: byes and losses, hidden
//! data, percentages at their edges, and the fields TCG+ may leave out.

use std::collections::HashMap;

use timtapper_tcg_plus::{Opponent, Player, TcgPlusError};

use crate::{
    client,
    server::{ok, serve},
};

const HISTORY: &str = include_str!("fixtures/history_swiss.json");
const BATTLE_ROYALE: &str = include_str!("fixtures/history_battle_royale.json");
const STANDINGS: &str = include_str!("fixtures/standings_swiss.json");
const STANDINGS_EMPTY: &str = include_str!("fixtures/standings_empty.json");

/// Whether `read` is `expected` to within a rounding error of a tenth of a percent.
fn about(read: Option<f64>, expected: f64) -> bool {
    read.is_some_and(|read| (read - expected).abs() < 1e-9)
}

fn named(name: &str, member: &str) -> Opponent {
    Opponent::Player(Player {
        name: Some(name.into()),
        member: Some(member.into()),
    })
}

#[tokio::test(flavor = "current_thread")]
async fn each_round_names_its_table_opponent_result_and_counts() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001/history", ok(HISTORY))])).await;
    let rounds = client(&base).history(1001).await.expect("an answer");
    assert_eq!(rounds.len(), 5);
    let first = &rounds[0];
    assert_eq!(first.round_no, Some(1));
    assert_eq!(first.table.as_deref(), Some("4"));
    assert_eq!(first.opponents, vec![named("Player B", "0000000002")]);
    assert_eq!(first.won, Some(true));
    assert_eq!((first.wins, first.losses, first.draws), (2, 0, 0));
    assert_eq!(first.match_point, Some(3));
    assert!(!first.user_data_hidden);
}

#[tokio::test(flavor = "current_thread")]
async fn a_bye_is_a_win_and_a_loss_marker_is_a_loss() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001/history", ok(HISTORY))])).await;
    let rounds = client(&base).history(1001).await.expect("an answer");
    assert_eq!(rounds[1].opponents, vec![Opponent::Bye]);
    assert_eq!(rounds[1].won, Some(true));
    assert_eq!(rounds[2].opponents, vec![Opponent::Loss]);
    assert_eq!(rounds[2].won, Some(false));
    assert_eq!(rounds[2].losses, 2);
}

#[tokio::test(flavor = "current_thread")]
async fn hidden_data_and_a_round_without_a_result_are_told_so() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001/history", ok(HISTORY))])).await;
    let rounds = client(&base).history(1001).await.expect("an answer");
    assert_eq!(rounds[3].opponents, vec![Opponent::Unknown]);
    assert!(rounds[3].user_data_hidden);
    assert_eq!(rounds[3].won, None);
    assert_eq!(rounds[3].match_point, None);
}

#[tokio::test(flavor = "current_thread")]
async fn both_lose_and_ascendance_flags_are_read() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001/history", ok(HISTORY))])).await;
    let last = client(&base).history(1001).await.expect("an answer").remove(4);
    assert!(last.both_lose);
    assert!(!last.both_win);
    assert!(last.win_ascendance);
    assert_eq!((last.wins, last.losses, last.draws), (1, 1, 1));
}

#[tokio::test(flavor = "current_thread")]
async fn a_battle_royale_is_unsupported_not_misread() {
    let (base, _) = serve(HashMap::from([("/api/user/event/9/history", ok(BATTLE_ROYALE))])).await;
    assert!(matches!(
        client(&base).history(9).await,
        Err(TcgPlusError::Unsupported(_))
    ));
}

#[tokio::test(flavor = "current_thread")]
async fn a_history_with_null_fields_reads_them_as_missing() {
    let body = r#"{"success":{"rounds":[{"round_no":1,"opponent_users":null,"is_by_win":null,
        "win_count":null,"lose_count":null,"draw_count":null,"match_point":null}]}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/event/1/history", ok(body))])).await;
    let rounds = client(&base).history(1).await.expect("an answer");
    assert!(rounds[0].opponents.is_empty());
    assert_eq!((rounds[0].wins, rounds[0].losses, rounds[0].draws), (0, 0, 0));
    assert_eq!(rounds[0].won, None);
}

#[tokio::test(flavor = "current_thread")]
async fn standings_read_every_row_with_its_percentages_as_fractions() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001/standing", ok(STANDINGS))])).await;
    let standings = client(&base).standings(1001).await.expect("an answer");
    assert_eq!(standings.round_no, Some(4));
    assert!(standings.rules.is_best_of_one && standings.rules.only_swiss && standings.rules.use_percentage);
    assert!(!standings.rules.only_bracket_single && !standings.rules.is_battle_royale);
    assert_eq!(standings.rows.len(), 4);
    let top = &standings.rows[0];
    assert_eq!(top.rank, Some(1));
    assert_eq!(top.display_name.as_deref(), Some("Player A"));
    assert_eq!(
        (top.wins, top.losses, top.draws, top.match_point),
        (Some(4), Some(0), Some(0), Some(12))
    );
    assert!(about(top.game_win, 1.0), "100% reads as 1.0");
    assert!(about(top.omw, 0.583), "58.3% reads as 0.583");
    assert!(about(top.ogw, 0.563));
    assert!(about(top.oomw, 0.624));
    assert!(top.is_own_team);
    assert_eq!(top.players[0].member.as_deref(), Some("0000000001"));
}

#[tokio::test(flavor = "current_thread")]
async fn zero_and_a_third_percentages_read_at_their_edges() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001/standing", ok(STANDINGS))])).await;
    let standings = client(&base).standings(1001).await.expect("an answer");
    let second = &standings.rows[1];
    assert!(about(second.game_win, 0.33), "33% reads as 0.33");
    assert!(about(second.omw, 0.0), "0% reads as 0.0");
    assert!(about(second.oomw, 0.33));
    assert!(standings.rows[2].game_win.is_some_and(|rate| (rate - 0.5).abs() < 1e-9));
}

#[tokio::test(flavor = "current_thread")]
async fn a_hidden_row_and_a_row_with_missing_fields_are_read_as_gaps() {
    let (base, _) = serve(HashMap::from([("/api/user/event/1001/standing", ok(STANDINGS))])).await;
    let standings = client(&base).standings(1001).await.expect("an answer");
    let hidden = &standings.rows[2];
    assert!(hidden.is_user_data_hidden);
    assert_eq!(hidden.display_name, None);
    assert_eq!(hidden.players, vec![Player::default()]);
    let sparse_row = &standings.rows[3];
    assert_eq!(sparse_row.rank, Some(4));
    assert_eq!(sparse_row.display_name.as_deref(), Some("Player E"));
    assert_eq!(
        (sparse_row.wins, sparse_row.game_win, sparse_row.omw),
        (None, None, None)
    );
    assert!(sparse_row.players.is_empty());
}

#[tokio::test(flavor = "current_thread")]
async fn an_empty_table_has_no_rows() {
    let (base, _) = serve(HashMap::from([("/api/user/event/5/standing", ok(STANDINGS_EMPTY))])).await;
    let standings = client(&base).standings(5).await.expect("an answer");
    assert!(standings.rows.is_empty());
    assert_eq!(standings.round_no, Some(0));
    assert!(!standings.rules.is_best_of_one);
}

#[tokio::test(flavor = "current_thread")]
async fn a_standings_answer_without_its_event_part_is_an_empty_table() {
    let (base, _) = serve(HashMap::from([("/api/user/event/2/standing", ok(r#"{"success":{}}"#))])).await;
    let standings = client(&base).standings(2).await.expect("an answer");
    assert!(standings.rows.is_empty());
    assert_eq!(standings.round_no, None);
}

#[tokio::test(flavor = "current_thread")]
async fn a_battle_royale_table_is_unsupported() {
    let body = r#"{"success":{"event":{"is_battle_royale":true,"rankings":[]}}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/event/8/standing", ok(body))])).await;
    assert!(matches!(
        client(&base).standings(8).await,
        Err(TcgPlusError::Unsupported(_))
    ));
}

#[tokio::test(flavor = "current_thread")]
async fn a_percentage_without_its_sign_or_out_of_range_is_refused_not_guessed() {
    for bad in ["\"58.3\"", "\"101%\"", "\"-1%\"", "58.3"] {
        let body =
            format!(r#"{{"success":{{"event":{{"rankings":[{{"rank":1,"opp_match_win_percentage":{bad}}}]}}}}}}"#);
        let (base, _) = serve(HashMap::from([("/api/user/event/3/standing", ok(&body))])).await;
        assert!(
            matches!(client(&base).standings(3).await, Err(TcgPlusError::Unexpected(_))),
            "{bad} must be refused"
        );
    }
}

/// Regression: the live answer sends the rules flags beside `event`, not inside it (2026-12-21); read only inside, a
/// best-of-one Regional imported as best of three.
#[tokio::test(flavor = "current_thread")]
async fn the_rules_flags_beside_the_event_are_read() {
    let body = r#"{"success":{"code":200,"event":{"rankings":[],"round_no":"10","win_count":"6"},
        "use_percentage":true,"is_best_of_one":true,"not_finished_use_point_event_flg":false,
        "only_swiss":false,"only_bracket_single":false,"is_battle_royale":false}}"#;
    let (base, _) = serve(HashMap::from([("/api/user/event/1002/standing", ok(body))])).await;
    let standings = client(&base).standings(1002).await.expect("an answer");
    assert_eq!(standings.round_no, Some(10));
    assert!(standings.rules.is_best_of_one && standings.rules.use_percentage);
    assert!(!standings.rules.only_swiss && !standings.rules.only_bracket_single);
}
