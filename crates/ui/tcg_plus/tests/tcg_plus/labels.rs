/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:21.147621
+ Revised: 	2026/12/21 16:10:35.320935
*/

//! The sentences the screens and the live notices are built from, in English and the translated languages.

use timtapper_i18n::Lang;
use timtapper_ui_tcg_plus::{LiveUpdate, PairedWith, RunPhase, RunView, live_text, progress_line};

fn en(text: &str) -> String {
    text.to_owned()
}

#[test]
fn a_paired_round_names_its_table_and_opponent() {
    let update = LiveUpdate::Paired {
        round: 3,
        table: Some("12".to_owned()),
        opponent: PairedWith::Player("Sample Player".to_owned()),
    };
    assert_eq!(live_text(&update, &en), "Round 3 is paired: table 12 vs. Sample Player");
}

#[test]
fn a_paired_round_without_a_table_or_name_still_says_it_is_paired() {
    let no_table = LiveUpdate::Paired {
        round: 4,
        table: None,
        opponent: PairedWith::Player("Sample Player".to_owned()),
    };
    assert_eq!(live_text(&no_table, &en), "Round 4 is paired: vs. Sample Player");
    let unknown = LiveUpdate::Paired {
        round: 4,
        table: None,
        opponent: PairedWith::Unknown,
    };
    assert_eq!(live_text(&unknown, &en), "Round 4 is paired");
}

#[test]
fn a_bye_and_an_automatic_loss_are_named_as_such() {
    let bye = LiveUpdate::Paired {
        round: 2,
        table: None,
        opponent: PairedWith::Bye,
    };
    assert_eq!(live_text(&bye, &en), "Round 2 is paired: a bye");
    let loss = LiveUpdate::Paired {
        round: 2,
        table: Some("3".to_owned()),
        opponent: PairedWith::Loss,
    };
    assert_eq!(live_text(&loss, &en), "Round 2 is paired: an automatic loss");
}

#[test]
fn the_end_gives_the_placing_with_and_without_the_players() {
    let with = LiveUpdate::Ended {
        place: 5,
        players: Some(32),
    };
    assert_eq!(live_text(&with, &en), "The event has ended: you finished #5 of 32");
    let without = LiveUpdate::Ended {
        place: 5,
        players: None,
    };
    assert_eq!(live_text(&without, &en), "The event has ended: you finished #5");
}

#[test]
fn a_live_notice_is_translated() {
    let update = LiveUpdate::Ended {
        place: 5,
        players: Some(32),
    };
    let es = |text: &str| Lang::Es.translate(text);
    assert_eq!(live_text(&update, &es), "El evento ha terminado: quedaste #5 de 32");
}

#[test]
fn the_progress_line_follows_the_phase() {
    let view = |phase, done, total, skipped, current: Option<&str>| RunView {
        phase,
        total,
        done,
        skipped,
        current: current.map(str::to_owned),
    };
    assert_eq!(progress_line(&RunView::idle(), &en), "");
    assert_eq!(
        progress_line(&view(RunPhase::Running, 12, 354, 0, Some("Regional")), &en),
        "12 of 354 · importing Regional"
    );
    assert_eq!(progress_line(&view(RunPhase::Running, 0, 3, 0, None), &en), "0 of 3");
    assert_eq!(
        progress_line(&view(RunPhase::Finished, 2, 3, 1, None), &en),
        "2 of 3 imported · 1 skipped"
    );
    assert_eq!(
        progress_line(&view(RunPhase::Cancelled, 1, 3, 0, None), &en),
        "Import cancelled at 1 of 3. Resume to continue."
    );
}
