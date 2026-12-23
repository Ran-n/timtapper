/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.781116
+ Revised: 	2026/12/23 15:00:24.094595
*/

//! One event in the list (the Python app's (1.5.0) `ui/events_view.py`'s `event_tile`): its type and record on the
//! first line, then its leader's framed face beside the name, the leader and the date with the round count and where
//! you finished; the leader's colours run down the tile's edge. The whole tile opens the event.

use dioxus::prelude::*;
use timtapper_events::{Event, Source};
use timtapper_i18n::{Translate, bracket_label, fill, standing_label};
use timtapper_ui_shared::{
    Card, EventTypePill, IconView, LeaderPortrait, RecordBadges, color_bands, event_path, icons, leader_of,
    use_appearance, use_leaders,
};

/// A space a line never breaks at, so "#3 of 32" is never split.
const NO_BREAK_SPACE: &str = "\u{a0}";

/// Whether an event has a possible duplicate (item 49): the card of either half shows the tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Twin {
    /// No possible duplicate.
    None,
    /// One half of a possible duplicate (the other is an event of the same day, one imported, one typed).
    Possible,
}

/// One event's tile.
#[component]
pub fn EventTile(event: Event, twin: Twin) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let leader = event.leader.as_ref().map(|r| leader_of(r, &leaders));
    let tr = |s: &str| appearance.tr(s);
    let rounds = rounds_text(&tr, event.rounds.len());
    let standing = appearance.with_tr(|t| standing_text(&event, t));
    let edge = edge_of(leader.as_ref());
    let today = timtapper_clock::today_local();
    let id = event.id;
    let leader_text = leader.as_ref().map(|l| (l.name.clone(), l.code.clone()));
    rsx! {
        Card { class: "event-tile", testid: "event-{id}", onclick: move |_| { navigator().push(event_path(id)); },
            span { class: "tile-edge", background: "{edge}" }
            div { class: "tile-top", "data-testid": "tile-top",
                EventTypePill { type_key: event.event_type.key() }
                if event.finished {
                    span { class: "state-tag", "data-testid": "event-state-tag", {tr("Finished")} }
                } else if event.date == today {
                    span { class: "state-tag", "data-testid": "event-state-tag", {tr("In progress")} }
                }
                if event.source == Source::TcgPlus {
                    span { class: "tcg-tag", "data-testid": "event-tcg-mark", title: tr("Gathered from Bandai TCG+"), "TCG+" }
                }
                if twin == Twin::Possible {
                    span { class: "state-tag", "data-testid": "possible-duplicate", {tr("Possible duplicate")} }
                }
                RecordBadges { record: event.record() }
            }
            div { class: "tile-body",
                LeaderPortrait { leader, size: 56.0 }
                div { class: "tile-texts",
                    span { class: "tile-name", "data-testid": "event-name", "{event.name}" }
                    LeaderLine { leader: leader_text, muted_text: tr("No leader chosen") }
                    div { class: "tile-facts",
                        span { class: "tile-date", "data-testid": "tile-date",
                            IconView { icon: icons::CALENDAR_TODAY_OUTLINED, size: 13.0, color: "var(--fg-muted)" }
                            "{event.date} · {rounds}"
                        }
                        if !event.store.is_empty() && event.store != event.name {
                            span { class: "tile-store", "data-testid": "tile-store", "{event.store}" }
                        }
                        if let Some(standing) = standing {
                            span { class: "tile-standing", "data-testid": "tile-standing",
                                IconView { icon: icons::EMOJI_EVENTS_OUTLINED, size: 14.0, color: "var(--tertiary)" }
                                "{standing}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The leader's name and card code on the tile ("Monkey.D.Luffy · OP05-060"), or "No leader chosen" in muted text.
#[component]
fn LeaderLine(leader: Option<(String, String)>, muted_text: String) -> Element {
    match leader {
        Some((name, code)) => rsx! {
            span { class: "tile-leader", "data-testid": "tile-leader",
                span { class: "tile-leader-name", "{name}" }
                span { class: "tile-leader-code", "data-testid": "tile-leader-code", " · {code}" }
            }
        },
        None => rsx! { span { class: "tile-leader muted", "data-testid": "tile-leader", "{muted_text}" } },
    }
}

/// The tile's left edge: the leader's colours, top to bottom (none for no leader).
fn edge_of(leader: Option<&timtapper_catalog::Leader>) -> String {
    color_bands(&leader.map(|l| l.colors.clone()).unwrap_or_default(), "to bottom")
}

/// "1 round", or the count of rounds.
fn rounds_text(tr: Translate<'_>, count: usize) -> String {
    match count {
        1 => tr("1 round"),
        n => fill(&tr("{n} rounds"), &[("n", &n.to_string())]),
    }
}

/// Where you finished, as standings are talked about: the bracket, then the place ("Top 4 · #3 of 32"), or
/// "Dropped"; its spaces never break.
fn standing_text(event: &Event, tr: timtapper_i18n::Translate<'_>) -> Option<String> {
    let parts: Vec<String> = [
        bracket_label(tr, event),
        standing_label(tr, event.placement, event.players),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(" · ").replace(' ', NO_BREAK_SPACE))
}
