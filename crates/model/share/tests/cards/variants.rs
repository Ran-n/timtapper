/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:42:30.923135
+ Revised: 	2026/12/10 11:52:45.468277
*/

//! Cards for the layout branches the Python goldens never reach: a standing with one field, rounds that fit only at
//! a smaller row height, records too wide for the largest size, more matchups than fit, a header that wraps beside
//! the leader's portrait, and the longest name with no space to wrap at. Each is pinned by an exact golden.

use timtapper_events::{Event, LeaderRef, Round};
use timtapper_share::{Context, StatsCard, WIDTH, matchups_card, summary_card};
use timtapper_stats::{Filters, matchups, summarize};

use crate::compare::{decode, golden};
use crate::fixtures::{leaders, other, swiss};
use crate::{SEA, english, event_png};

/// `n` Swiss rounds alternating a win and a loss, against leader 2.
fn alternating(n: u32) -> Vec<Round> {
    (1..=n)
        .map(|no| swiss(no, 2, (if no % 2 == 1 { "W" } else { "L" }, true, Some(true))))
        .collect()
}

#[test]
fn a_standing_with_only_a_placement_or_only_a_drop_still_shows_its_band() {
    let mut placed = other();
    placed.placement = Some(5);
    golden("event-card-placement-only", &event_png(&placed));
    let mut dropped = other();
    dropped.dropped = true;
    golden("event-card-dropped-only", &event_png(&dropped));
}

#[test]
fn rounds_that_fit_only_at_a_smaller_height_take_it() {
    // eight rounds still fit at the largest row height; ten take a smaller one
    let mut tight = other();
    tight.rounds = alternating(10);
    golden("event-card-tight-rounds", &event_png(&tight));
}

#[test]
fn a_record_too_wide_for_the_largest_size_shrinks_in_place() {
    let mut long = other();
    long.rounds = alternating(200);
    golden("event-card-big-record", &event_png(&long));
    let leaders = leaders();
    let ctx = Context {
        leaders: &leaders,
        tr: &english,
    };
    // 100-100 still fits the summary's record panel at the largest size; 200-200 shrinks there
    long.rounds = alternating(400);
    let summary = summarize(&[long], &Filters::default());
    let card = StatsCard {
        scope: "Playing Monkey.D.Luffy · every set since the very first one, all event types, every week of the year",
        summary: &summary,
        own: leaders.get("OP09-061"),
    };
    golden("summary-card-big-record", &summary_card(&card, &ctx).expect("renders"));
}

/// An event against fifteen different opponents, all unknown to the card, beaten by all but every fourth.
fn fifteen_opponents() -> Event {
    let mut many = other();
    many.rounds = (1..=15)
        .map(|no| {
            let result = if no % 4 == 0 { "W" } else { "L" }; // a 0 % matchup draws an empty bar
            let mut round = swiss(no, 2, (result, no % 3 == 0, Some(true)));
            round.opponent = Some(LeaderRef {
                code: format!("OP99-{no:03}"),
                name: format!("Opponent {no}"),
            });
            round
        })
        .collect();
    many
}

#[test]
fn more_matchups_than_fit_end_in_a_more_line_and_the_header_wraps_beside_the_portrait() {
    let leaders = leaders();
    let ctx = Context {
        leaders: &leaders,
        tr: &english,
    };
    let events = [fifteen_opponents()];
    let summary = summarize(&events, &Filters::default());
    let card = StatsCard {
        scope: "Playing Monkey.D.Luffy · every set since the very first one, all event types",
        summary: &summary,
        own: leaders.get("OP09-061"),
    };
    let ms = matchups(&events, &Filters::default());
    golden("matchups-card-many", &matchups_card(&card, &ms, &ctx).expect("renders"));
}

#[test]
fn the_longest_name_without_a_space_breaks_between_letters_inside_the_margins() {
    let mut wide = other();
    wide.name = "W".repeat(timtapper_events::EVENT_NAME_MAX);
    let png = event_png(&wide);
    golden("event-card-unbreakable-name", &png);
    let margin_ink = decode(&png)
        .enumerate_pixels()
        .filter(|(x, y, p)| (*x < 60 || *x >= WIDTH - 60) && *y < 400 && p.0 != SEA)
        .count();
    assert_eq!(margin_ink, 0, "nothing drawn into the side margins");
}
