/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:23.458614
+ Revised: 	2026/12/23 02:35:10.786552
*/

//! One tile in each state.

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_i18n::Lang;
use timtapper_ui_events::{EventTile, Twin};
use timtapper_ui_shared::test_support::{Harness, Setup, render_with};

use crate::fixtures::locals;

#[derive(Clone, PartialEq)]
struct TileIn {
    setup: Setup,
    event: Event,
}

fn tile(event: Event, lang: Lang) -> String {
    render_with(
        |t: TileIn| rsx! { Harness { setup: t.setup, EventTile { event: t.event, twin: Twin::None } } },
        TileIn {
            setup: Setup::new().speaking(lang),
            event,
        },
    )
}

#[test]
fn a_tile_shows_type_record_name_leader_date_and_standing() {
    let page = tile(locals(), Lang::En);
    for text in [
        "Locals",
        "2-1",
        "Sunday locals",
        "Roronoa Zoro",
        "2026-10-05 · 3 rounds",
    ] {
        assert!(page.contains(text), "{text}: {page}");
    }
    assert!(page.contains("Top\u{a0}4\u{a0}·\u{a0}#3\u{a0}of\u{a0}32"), "{page}");
}

#[test]
fn a_tile_without_a_leader_says_none_was_chosen() {
    let mut event = locals();
    event.leader = None;
    let page = tile(event, Lang::En);
    assert!(
        page.contains("tile-leader muted") && page.contains("No leader chosen"),
        "{page}"
    );
}

#[test]
fn a_dropped_event_says_so() {
    let mut event = locals();
    event.dropped = true;
    assert!(tile(event, Lang::En).contains("Dropped"));
}

#[test]
fn an_event_without_a_standing_shows_none() {
    let mut event = locals();
    (event.placement, event.players) = (None, None);
    assert!(!tile(event, Lang::En).contains("tile-standing"));
}

#[test]
fn every_standing_reads_as_python() {
    for (placement, players, text) in [
        (Some(1), Some(8), "1st\u{a0}place\u{a0}·\u{a0}#1\u{a0}of\u{a0}8"),
        (Some(2), None, "2nd\u{a0}place\u{a0}·\u{a0}#2"),
        (None, Some(16), "16\u{a0}players"),
    ] {
        let mut event = locals();
        (event.placement, event.players) = (placement, players);
        let page = tile(event, Lang::En);
        assert!(page.contains(text), "{text}: {page}");
    }
}

#[test]
fn a_tile_speaks_the_chosen_language() {
    let page = tile(locals(), Lang::Es);
    assert!(
        page.contains(&Lang::Es.translate("{n} rounds").replace("{n}", "3")),
        "{page}"
    );
    assert!(page.contains(&timtapper_i18n::event_type_label(
        &|s: &str| Lang::Es.translate(s),
        "locals"
    )));
}

#[test]
fn an_event_gathered_from_tcg_plus_carries_the_mark_and_a_typed_one_does_not() {
    let typed = tile(locals(), Lang::En);
    assert!(!typed.contains("event-tcg-mark"), "{typed}");
    let mut gathered = locals();
    gathered.source = timtapper_events::Source::TcgPlus;
    let page = tile(gathered, Lang::Es);
    assert!(page.contains("data-testid=\"event-tcg-mark\""), "{page}");
    assert!(page.contains("TCG+"), "{page}");
}

#[test]
fn a_finished_event_carries_the_finished_tag() {
    let mut event = locals();
    event.finished = true;
    let page = tile(event, Lang::En);
    assert!(
        page.contains("data-testid=\"event-state-tag\"") && page.contains(">Finished<"),
        "{page}"
    );
}

#[test]
fn an_event_of_today_still_open_is_in_progress() {
    let mut event = locals();
    event.finished = false;
    event.date = timtapper_clock::today_local();
    let page = tile(event, Lang::En);
    assert!(page.contains(">In progress<"), "{page}");
    assert!(!page.contains(">Finished<"), "{page}");
}

#[test]
fn an_older_open_event_carries_no_state_tag() {
    let mut event = locals();
    event.finished = false;
    event.date = "2000-01-01".into();
    let page = tile(event, Lang::En);
    assert!(!page.contains("event-state-tag"), "{page}");
}

#[test]
fn a_tile_shows_the_store_after_the_date_when_there_is_one() {
    let mut event = locals();
    event.store = "Sample Store".into();
    let page = tile(event, Lang::En);
    assert!(
        page.contains("data-testid=\"tile-store\"") && page.contains("Sample Store"),
        "{page}"
    );
    let bare = tile(locals(), Lang::En);
    assert!(!bare.contains("tile-store"), "no store, no line: {bare}");
}

#[test]
fn the_leader_line_shows_the_card_code_after_the_name() {
    let mut event = locals();
    event.leader = Some(timtapper_events::LeaderRef {
        code: "OP05-060".into(),
        name: "Monkey.D.Luffy".into(),
    });
    let page = tile(event, Lang::En);
    assert!(page.contains("Monkey.D.Luffy") && page.contains("OP05-060"), "{page}");
    let line = page.find("tile-leader-name").expect("the name");
    assert!(page.find("tile-leader-code").expect("the code") > line, "{page}");
}

#[test]
fn a_leader_missing_from_the_catalogue_still_shows_its_stored_code() {
    let mut event = locals();
    event.leader = Some(timtapper_events::LeaderRef {
        code: "OP99-999".into(),
        name: "Retired leader".into(),
    });
    let page = tile(event, Lang::En);
    assert!(page.contains("Retired leader") && page.contains("OP99-999"), "{page}");
}
