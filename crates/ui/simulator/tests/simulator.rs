/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.917199
+ Revised: 	2026/12/24 19:27:48.775276
*/

//! The rank simulator: the record's steps and bounds, and the tab rendered to HTML (dioxus-ssr) from what it
//! remembers. Taps are the rendered suite's (`tests/rendered_rust/test_rs_simulator.py`).

use dioxus::prelude::*;
use proptest::prelude::*;
use timtapper_events::MAX_SWISS_ROUNDS;
use timtapper_i18n::Lang;
use timtapper_prefs::{SIMULATOR_PLAYERS, SIMULATOR_RECORD, SIMULATOR_ROUNDS};
use timtapper_ui_shared::{
    SettingsStore,
    test_support::{Harness, Setup, render_with},
};
use timtapper_ui_simulator::{Side, SimRecord, SimulatorTab};

fn page(setup: Setup) -> String {
    render_with(|setup: Setup| rsx! { Harness { setup, SimulatorTab {} } }, setup)
}

fn remembering(players: &str, record: &str) -> Setup {
    let setup = Setup::new();
    setup.settings.set(SIMULATOR_PLAYERS, players).expect("kept");
    setup.settings.set(SIMULATOR_RECORD, record).expect("kept");
    setup
}

const fn rec(wins: usize, losses: usize) -> SimRecord {
    SimRecord { wins, losses }
}

#[test]
fn a_record_is_kept_and_read_as_wins_dash_losses() {
    assert_eq!(SimRecord::parse("4-1"), Some(rec(4, 1)));
    assert_eq!(SimRecord::parse(" 0 - 3 "), Some(rec(0, 3)));
    assert_eq!(rec(4, 1).key(), "4-1");
    for bad in ["", "4", "4-", "x-1", "0-0", "-1-2", "15-6"] {
        assert_eq!(SimRecord::parse(bad), None, "{bad:?}");
    }
    assert_eq!(SimRecord::default(), rec(3, 1));
}

#[test]
fn steps_stop_at_one_round_and_at_the_most_swiss_rounds() {
    assert_eq!(rec(3, 1).more(Side::Wins), Some(rec(4, 1)));
    assert_eq!(rec(3, 1).fewer(Side::Losses), Some(rec(3, 0)));
    assert_eq!(rec(1, 0).fewer(Side::Wins), None, "a record has at least one round");
    assert_eq!(rec(0, 2).fewer(Side::Wins), None, "no fewer than none");
    let longest = rec(MAX_SWISS_ROUNDS, 0);
    assert_eq!(longest.more(Side::Losses), None);
    assert_eq!(
        rec(3, 1).same_rounds(),
        [rec(4, 0), rec(3, 1), rec(2, 2), rec(1, 3), rec(0, 4)]
    );
}

proptest! {
    /// Any record a step leads to is one the simulator can keep and read back.
    #[test]
    fn every_step_keeps_a_record_that_reads_back(wins in 0usize..=MAX_SWISS_ROUNDS, losses in 0usize..=MAX_SWISS_ROUNDS) {
        prop_assume!((1..=MAX_SWISS_ROUNDS).contains(&(wins + losses)));
        let start = rec(wins, losses);
        prop_assert_eq!(SimRecord::parse(&start.key()), Some(start));
        for side in [Side::Wins, Side::Losses] {
            for next in [start.more(side), start.fewer(side)].into_iter().flatten() {
                prop_assert_eq!(SimRecord::parse(&next.key()), Some(next));
                prop_assert_eq!(next.rounds().abs_diff(start.rounds()), 1);
            }
        }
    }
}

#[test]
fn a_remembered_field_and_record_show_their_top_and_every_record() {
    let html = page(remembering("32", "4-1"));
    assert!(html.contains("value=\"32\""), "{html}");
    assert!(html.contains("data-testid=\"sim-wins-value\">4<"), "{html}");
    // 5 rounds of 32: one 5-0, five 4-1, so 4-1 is about #2–#6
    assert!(html.contains("data-testid=\"sim-top\">Top 4<"), "{html}");
    assert!(html.contains("about #2–#6 of 32"), "{html}");
    assert!(html.contains("Every record after 5 rounds"), "{html}");
    for row in ["5-0", "4-1", "3-2", "2-3", "1-4", "0-5"] {
        assert!(
            html.contains(&format!("data-testid=\"sim-row-{row}\"")),
            "{row}: {html}"
        );
    }
    assert!(
        html.contains("aria-current=\"true\" data-testid=\"sim-row-4-1\""),
        "the asked record is marked: {html}"
    );
    assert!(
        html.contains("data-testid=\"sim-row-5-0\"") && html.contains("The final"),
        "{html}"
    );
}

/// Regression: with rounds still to play (3-1 of 5 rounds), the card treating the record as final ("Top 8 · about
/// #3–#10") contradicted the answer above it (best #2, worst #16): it shows only once the record is final.
#[test]
fn a_record_with_rounds_left_shows_the_answer_not_a_final_finish() {
    let html = page(remembering("32", "3-1"));
    assert!(html.contains("data-testid=\"sim-answer\""), "{html}");
    assert!(!html.contains("data-testid=\"sim-result\""), "{html}");
    let final_record = page(remembering("32", "3-2"));
    assert!(final_record.contains("data-testid=\"sim-result\""), "{final_record}");
}

#[test]
fn without_a_field_size_it_asks_for_one() {
    let html = page(Setup::new());
    assert!(html.contains("data-testid=\"sim-prompt\""), "{html}");
    assert!(!html.contains("data-testid=\"sim-result\""), "{html}");
    assert!(
        html.contains("data-testid=\"sim-wins-value\">3<"),
        "3-1 by default: {html}"
    );
    let junk = page(remembering("lots", "nine"));
    assert!(
        junk.contains("data-testid=\"sim-prompt\"") && junk.contains("data-testid=\"sim-losses-value\">1<"),
        "{junk}"
    );
}

/// Regression: a big field over many rounds searched for minutes with the window frozen.
#[test]
fn a_field_too_big_to_work_out_says_so_and_does_not_hold_the_screen() {
    let html = page(remembering("99999", "9-9"));
    assert!(
        html.contains("data-testid=\"sim-no-answer\"") && html.contains("for 99999 players"),
        "{html}"
    );
    assert!(
        !html.contains("data-testid=\"sim-prompt\""),
        "the size is typed: {html}"
    );
}

/// Regression: the answer for the record showed with "can't be worked out" under it, as only the table of every
/// record was too big.
#[test]
fn an_answer_never_shows_with_the_sentence_that_there_is_none() {
    let setup = remembering("99999", "18-0");
    setup.settings.set(SIMULATOR_ROUNDS, "18").expect("kept");
    let html = page(setup);
    assert!(html.contains("data-testid=\"sim-answer\""), "{html}");
    assert!(!html.contains("data-testid=\"sim-no-answer\""), "{html}");
}

/// Regression: a record that can't happen (a lone player always has the bye, a win) asked for the players again.
#[test]
fn a_record_that_cannot_happen_says_so_instead_of_asking_for_the_players() {
    let html = page(remembering("1", "0-1"));
    assert!(html.contains("data-testid=\"sim-no-answer\""), "{html}");
    assert!(!html.contains("data-testid=\"sim-prompt\""), "{html}");
}

#[test]
fn the_bounds_switch_their_buttons_off() {
    let html = page(remembering("8", "1-0"));
    assert!(
        html.contains("data-testid=\"sim-wins-fewer\" aria-label=\"Fewer wins\" aria-disabled=\"true\""),
        "{html}"
    );
    assert!(
        !html.contains(" disabled=\"\""),
        "a button at its limit stays focusable: {html}"
    );
}

#[test]
fn it_speaks_the_users_language() {
    let html = page(remembering("32", "4-1").speaking(Lang::Gl));
    assert!(
        html.contains("Vitorias") && html.contains("Cada récord tras 5 roldas") && html.contains("A final"),
        "{html}"
    );
}

#[test]
fn a_stepper_at_its_limit_stays_focusable_and_says_so() {
    let html = page(remembering("32", "1-0"));
    let fewer = html
        .split("data-testid=\"sim-wins-fewer\"")
        .nth(1)
        .and_then(|rest| rest.split('>').next())
        .expect("the fewer-wins button");
    assert!(fewer.contains("aria-disabled=\"true\""), "{fewer}");
    assert!(
        !fewer.contains("disabled=\"\"") && !fewer.contains(" disabled"),
        "{fewer}"
    );
    assert!(
        !fewer.contains("tabindex"),
        "a focused button must not leave the tab order: {fewer}"
    );
}

#[test]
fn a_stepper_below_its_limit_is_enabled() {
    let html = page(remembering("32", "3-1"));
    let more = html
        .split("data-testid=\"sim-wins-more\"")
        .nth(1)
        .and_then(|rest| rest.split('>').next())
        .expect("the more-wins button");
    assert!(more.contains("aria-disabled=\"false\""), "{more}");
}

#[test]
fn a_record_in_a_field_shows_the_best_worst_likely_and_cut_answer() {
    let html = page(remembering("300", "2-0"));
    assert!(html.contains("data-testid=\"sim-answer\""), "{html}");
    assert!(html.contains("Best still possible: #"), "{html}");
    assert!(html.contains("Worst still possible: #"), "{html}");
    assert!(html.contains("Most likely: #"), "{html}");
    assert!(html.contains("Top cut: win 4 in a row from #"), "{html}");
}

#[test]
fn the_answer_follows_the_rounds_and_target_kept_for_the_tab() {
    let setup = remembering("300", "2-0");
    setup
        .settings
        .set(timtapper_prefs::SIMULATOR_TARGET, "64")
        .expect("kept");
    let html = page(setup);
    assert!(html.contains("data-testid=\"sim-target\""), "{html}");
    assert!(html.contains("Top 64 is"), "{html}");
}
