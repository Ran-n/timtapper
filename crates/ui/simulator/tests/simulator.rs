/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.917199
+ Revised: 	2026/12/25 18:00:02.534308
*/

//! The rank simulator: the record's steps and bounds, and the tab rendered to HTML (dioxus-ssr) from what it
//! remembers. Taps are the rendered suite's (`tests/rendered_rust/test_rs_simulator.py`).

use dioxus::prelude::*;
use proptest::prelude::*;
use timtapper_i18n::Lang;
use timtapper_prefs::{SIMULATOR_PLAYERS, SIMULATOR_RECORD, SIMULATOR_ROUNDS};
use timtapper_standings::MAX_ROUNDS;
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
    let longest = rec(MAX_ROUNDS, 0);
    assert_eq!(longest.more(Side::Losses), None);
}

proptest! {
    /// Any record a step leads to is one the simulator can keep and read back.
    #[test]
    fn every_step_keeps_a_record_that_reads_back(wins in 0usize..=MAX_ROUNDS, losses in 0usize..=MAX_ROUNDS) {
        prop_assume!((1..=MAX_ROUNDS).contains(&(wins + losses)));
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

/// The text of the row of `record` in `html`, tags dropped.
fn row(html: &str, record: &str) -> String {
    let start = html
        .find(&format!("data-testid=\"sim-row-{record}\""))
        .unwrap_or_else(|| panic!("no row {record}: {html}"));
    let row = &html[start..];
    let row = &row[..row.find("</div>").expect("closed")];
    let mut text = String::new();
    let mut inside = true;
    for c in row.chars() {
        match c {
            '<' => inside = true,
            '>' => {
                inside = false;
                text.push(' ');
            }
            c if !inside => text.push(c),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn a_field_size_alone_shows_where_every_record_finishes() {
    let html = page(remembering("64", "3-1"));
    assert_eq!(row(&html, "6-0"), "6-0 1st place top 2 % #1");
    assert_eq!(row(&html, "5-1"), "5-1 Top 8 top 11 % #2–#7");
    assert_eq!(row(&html, "4-2"), "4-2 Top 32 top 35 % #8–#22");
    assert_eq!(row(&html, "0-6"), "0-6 Outside the top 32 top 100 % #64");
    assert_eq!(
        html.matches("data-testid=\"sim-row-").count(),
        7,
        "every record of six rounds"
    );
}

#[test]
fn a_range_is_never_named_by_its_middle() {
    // regression: 4-1 of 32 read "Top 4" although it can finish sixth
    assert_eq!(row(&page(remembering("32", "3-1")), "4-1"), "4-1 Top 8 top 19 % #2–#6");
}

#[test]
fn the_typed_rounds_take_the_place_of_the_rules() {
    let setup = remembering("1280", "3-1");
    let html = page(setup.clone());
    assert!(
        html.contains("placeholder=\"11\"") && html.contains("sim-row-11-0"),
        "{html}"
    );
    setup.settings.set(SIMULATOR_ROUNDS, "10").expect("kept");
    let html = page(setup);
    assert!(
        html.contains("sim-row-10-0") && !html.contains("sim-row-11-0"),
        "{html}"
    );
}

#[test]
fn a_record_so_far_shows_which_tops_it_can_still_reach() {
    // 3-1 of 32 players over five rounds: 4-1 or 3-2, so the top 16 is sure and the first place is gone
    let html = page(remembering("32", "3-1"));
    assert!(html.contains("data-testid=\"tops\""), "{html}");
    let status = |top: &str| {
        let from = html.find(&format!("data-testid=\"top-{top}\"")).expect("a top");
        let rest = &html[from..];
        let at = rest.find("data-testid=\"top-status\">").expect("a status") + 25;
        rest[at..at + rest[at..].find('<').expect("closed")].to_owned()
    };
    assert!(status("8").starts_with("about "), "an estimate: {html}");
    assert_eq!(status("16"), "Guaranteed");
    assert!(html.contains("each of your rounds counts as a coin flip"), "{html}");
}

#[test]
fn with_no_field_it_asks_for_one() {
    let html = page(Setup::new());
    assert!(html.contains("data-testid=\"sim-prompt\""), "{html}");
    assert!(
        !html.contains("data-testid=\"sim-table\"") && !html.contains("data-testid=\"tops\""),
        "{html}"
    );
    let junk = page(remembering("many", "lots"));
    assert!(junk.contains("data-testid=\"sim-prompt\""), "{junk}");
}

#[test]
fn a_field_the_rules_have_no_rounds_for_asks_for_them() {
    let setup = remembering("5000", "3-1");
    let html = page(setup.clone());
    assert!(html.contains("Type the rounds"), "{html}");
    setup.settings.set(SIMULATOR_ROUNDS, "10").expect("kept");
    assert!(page(setup).contains("sim-row-10-0"));
}

#[test]
fn an_event_too_big_to_work_out_says_so() {
    let setup = remembering("9999", "3-1");
    setup.settings.set(SIMULATOR_ROUNDS, "20").expect("kept");
    let html = page(setup);
    assert!(
        html.contains("20 rounds can&#x27;t be worked out for 9999 players") || html.contains("sim-no-answer"),
        "{html}"
    );
}

#[test]
fn a_record_longer_than_the_event_says_so_and_only_steps_back() {
    let html = page(remembering("8", "4-1"));
    assert!(html.contains("data-testid=\"sim-no-record\""), "{html}");
    assert!(html.contains("sim-row-3-0"), "the quick check stays: {html}");
}

#[test]
fn the_tab_speaks_galician() {
    let mut setup = remembering("64", "3-1");
    setup.lang = Lang::Gl;
    let html = page(setup);
    assert!(
        html.contains("Onde remata cada récord") && html.contains("Roldas suízas"),
        "{html}"
    );
}
