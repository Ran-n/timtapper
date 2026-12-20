/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.701673
+ Revised: 	2026/12/20 17:15:18.105822
*/

//! The share cards: pinned against reviewed goldens, laid out as the Python cards, and readable whatever the text.

mod compare;
mod fixtures;
mod variants;

use timtapper_events::Event;
use timtapper_share::{Context, HEIGHT, Leaders, StatsCard, WIDTH, event_card, matchups_card, summary_card};
use timtapper_stats::{Filters, matchups, summarize};

use compare::{decode, golden, layout_difference};
use fixtures::{event, leaders, other};

/// How far a card may stray from the Python one at layout level: the share of 108 × 135 pixels off by more than 40.
const LAYOUT_LIMIT: f64 = 0.03;
const SEA: [u8; 3] = [13, 22, 38];
const WON: [u8; 3] = [72, 199, 120];

fn english(s: &str) -> String {
    s.to_owned()
}

fn event_png(event: &Event) -> Vec<u8> {
    let leaders = leaders();
    let ctx = Context {
        leaders: &leaders,
        tr: &english,
    };
    event_card(event, "Regional", &ctx).expect("renders")
}

fn stats_pngs() -> (Vec<u8>, Vec<u8>) {
    let leaders = leaders();
    let ctx = Context {
        leaders: &leaders,
        tr: &english,
    };
    let events = [event(), other()];
    let summary = summarize(&events, &Filters::default());
    let narrowed = StatsCard {
        scope: "Playing Monkey.D.Luffy",
        summary: &summary,
        own: leaders.get("OP09-061"),
    };
    let all = StatsCard {
        scope: "All leaders · OP16",
        summary: &summary,
        own: None,
    };
    let ms = matchups(&events, &Filters::default());
    (
        matchups_card(&narrowed, &ms, &ctx).expect("renders"),
        summary_card(&all, &ctx).expect("renders"),
    )
}

#[test]
fn cards_are_portrait_four_by_five() {
    let card = decode(&event_png(&event()));
    assert_eq!(card.dimensions(), (WIDTH, HEIGHT));
    assert_eq!(WIDTH * 5, HEIGHT * 4);
}

#[test]
fn the_event_card_matches_its_golden_and_the_python_layout() {
    let png = event_png(&event());
    golden("event-card", &png);
    let off = layout_difference("event-card", &png, 40);
    assert!(
        off < LAYOUT_LIMIT,
        "{:.2}% of the layout differs from Python's card",
        off * 100.0
    );
}

#[test]
fn the_stats_cards_match_their_goldens_and_the_python_layout() {
    let (matchups_png, summary_png) = stats_pngs();
    golden("matchups-card", &matchups_png);
    golden("summary-card", &summary_png);
    for (name, png) in [("matchups-card", &matchups_png), ("summary-card", &summary_png)] {
        let off = layout_difference(name, png, 40);
        assert!(
            off < LAYOUT_LIMIT,
            "{name}: {:.2}% of the layout differs from Python's card",
            off * 100.0
        );
    }
}

#[test]
fn long_names_render_whole_and_inside_the_margins() {
    let mut long = event();
    long.name = "The Grand Line Treasure Cup Regional Qualifier Extravaganza "
        .repeat(3)
        .trim()
        .to_owned();
    assert!(long.name.len() >= 120);
    let png = event_png(&long);
    golden("event-card-long-name", &png);
    let margin_ink = decode(&png)
        .enumerate_pixels()
        .filter(|(x, y, p)| (*x < 60 || *x >= WIDTH - 60) && *y < 400 && p.0 != SEA)
        .count();
    assert_eq!(margin_ink, 0, "nothing drawn into the side margins");
}

#[test]
fn more_rounds_than_fit_end_in_a_more_line_above_the_footer() {
    let mut many = other();
    many.rounds = (1..=20)
        .map(|n| fixtures::swiss(n, 2, ("W", true, Some(true))))
        .collect();
    let png = event_png(&many);
    golden("event-card-many-rounds", &png);
    let won_in_footer = decode(&png)
        .enumerate_pixels()
        .filter(|(_, y, p)| *y >= HEIGHT - 110 && p.0 == WON)
        .count();
    assert_eq!(won_in_footer, 0, "no round drawn into the footer's room");
}

#[test]
fn an_empty_event_and_empty_stats_still_render() {
    let mut empty = other();
    empty.rounds.clear();
    golden("event-card-empty", &event_png(&empty));
    let leaders = leaders();
    let ctx = Context {
        leaders: &leaders,
        tr: &english,
    };
    let summary = summarize(&[], &Filters::default());
    let card = StatsCard {
        scope: "All leaders",
        summary: &summary,
        own: None,
    };
    golden(
        "matchups-card-empty",
        &matchups_card(&card, &[], &ctx).expect("renders"),
    );
    golden("summary-card-empty", &summary_card(&card, &ctx).expect("renders"));
}

#[test]
fn leaders_the_card_does_not_know_draw_as_empty_tiles() {
    let none = Leaders::new();
    let ctx = Context {
        leaders: &none,
        tr: &english,
    };
    golden(
        "event-card-unknown-leaders",
        &event_card(&event(), "Regional", &ctx).expect("renders"),
    );
}

/// "Other leader", yours and an opponent's: its own picture, and no code under your leader's name.
#[test]
fn the_stand_in_shows_its_picture_and_no_code() {
    let code = timtapper_events::STAND_IN_CODE;
    let path = format!(
        "{}/../../app/timtapper/assets/leaders/{code}.webp",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut known = leaders();
    known.insert(
        code.into(),
        timtapper_share::CardLeader {
            code: code.into(),
            name: "Other leader".into(),
            colors: Vec::new(),
            portrait: Some(image::open(path).expect("bundled picture").to_rgb8()),
        },
    );
    let stand_in = timtapper_events::LeaderRef {
        code: code.into(),
        name: "Other leader".into(),
    };
    let mut event = event();
    event.leader = Some(stand_in.clone());
    event.rounds[0].opponent = Some(stand_in);
    let ctx = Context {
        leaders: &known,
        tr: &english,
    };
    golden(
        "event-card-stand-in",
        &event_card(&event, "Regional", &ctx).expect("renders"),
    );
}

#[test]
fn texts_go_through_the_readers_language() {
    let leaders = leaders();
    let shout = |s: &str| s.to_uppercase();
    let ctx = Context {
        leaders: &leaders,
        tr: &shout,
    };
    let shouted = event_card(&event(), "Regional", &ctx).expect("renders");
    assert_ne!(
        decode(&event_png(&event())),
        decode(&shouted),
        "translated texts change the card"
    );
}

#[test]
fn the_spanish_event_card_matches_its_golden_and_the_python_layout() {
    let leaders = leaders();
    let spanish = |s: &str| timtapper_i18n::Lang::Es.translate(s);
    let ctx = Context {
        leaders: &leaders,
        tr: &spanish,
    };
    let regional = timtapper_i18n::event_type_label(&spanish, "regional");
    let png = event_card(&event(), &regional, &ctx).expect("renders");
    golden("event-card-es", &png);
    let off = layout_difference("event-card-es", &png, 40);
    assert!(
        off < LAYOUT_LIMIT,
        "{:.2}% of the layout differs from Python's card",
        off * 100.0
    );
}

#[test]
fn a_long_leader_name_renders_whole_on_every_card() {
    let mut leaders = leaders();
    let long =
        "Monkey.D.Luffy the Straw Hat Captain of the Grand Line Who Will Become King of the Pirates Someday Soon";
    assert!(long.len() >= 100);
    for leader in leaders.values_mut() {
        leader.name = long.to_owned();
    }
    let ctx = Context {
        leaders: &leaders,
        tr: &english,
    };
    golden(
        "event-card-long-leader",
        &event_card(&event(), "Regional", &ctx).expect("renders"),
    );
    let events = [event(), other()];
    let summary = summarize(&events, &Filters::default());
    let card = StatsCard {
        scope: "All leaders",
        summary: &summary,
        own: None,
    };
    let ms = matchups(&events, &Filters::default());
    golden(
        "matchups-card-long-leader",
        &matchups_card(&card, &ms, &ctx).expect("renders"),
    );
    golden("summary-card-long-leader", &summary_card(&card, &ctx).expect("renders"));
}
