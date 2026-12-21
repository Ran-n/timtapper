/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:23.458614
+ Revised: 	2026/12/21 15:20:57.905852
*/

//! One tile in each state.

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_i18n::Lang;
use timtapper_ui_events::EventTile;
use timtapper_ui_shared::test_support::{Harness, Setup, render_with};

use crate::fixtures::locals;

#[derive(Clone, PartialEq)]
struct TileIn {
    setup: Setup,
    event: Event,
}

fn tile(event: Event, lang: Lang) -> String {
    render_with(
        |t: TileIn| rsx! { Harness { setup: t.setup, EventTile { event: t.event } } },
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
