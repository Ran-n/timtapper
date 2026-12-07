/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.781116
+ Revised: 	2026/12/05 22:59:10.229506
*/

//! One event in the list (`ui/events_view.py`'s `event_tile`): its type and record on the first line, then its leader's
//! framed face beside the name, the leader and the date with the round count and where you finished; the leader's
//! colours run down the tile's edge. The whole tile opens the event.

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_i18n::{bracket_label, fill, standing_label};
use timtapper_ui_shared::{
    Card, EventTypePill, IconView, LeaderPortrait, RecordBadges, color_bands, event_path, icons, leader_of,
    use_appearance, use_leaders,
};

/// A space a line never breaks at, so "#3 of 32" is never split.
const NO_BREAK_SPACE: &str = "\u{a0}";

/// One event's tile.
#[component]
pub fn EventTile(event: Event) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let leader = event.leader.as_ref().map(|r| leader_of(r, &leaders));
    let tr = |s: &str| appearance.tr(s);
    let rounds = match event.rounds.len() {
        1 => tr("1 round"),
        n => fill(&tr("{n} rounds"), &[("n", &n.to_string())]),
    };
    let standing = appearance.with_tr(|t| standing_text(&event, t));
    let edge = color_bands(
        &leader.as_ref().map(|l| l.colors.clone()).unwrap_or_default(),
        "to bottom",
    );
    let id = event.id;
    let leader_name = leader.as_ref().map(|l| l.name.clone());
    rsx! {
        Card { class: "event-tile", testid: "event-{id}", onclick: move |_| { navigator().push(event_path(id)); },
            span { class: "tile-edge", background: "{edge}" }
            div { class: "tile-top", "data-testid": "tile-top",
                EventTypePill { type_key: event.event_type.key() }
                RecordBadges { record: event.record() }
            }
            div { class: "tile-body",
                LeaderPortrait { leader, size: 56.0 }
                div { class: "tile-texts",
                    span { class: "tile-name", "data-testid": "event-name", "{event.name}" }
                    if let Some(name) = leader_name {
                        span { class: "tile-leader", "data-testid": "tile-leader", "{name}" }
                    } else {
                        span { class: "tile-leader muted", "data-testid": "tile-leader", {tr("No leader chosen")} }
                    }
                    div { class: "tile-facts",
                        span { class: "tile-date", "data-testid": "tile-date",
                            IconView { icon: icons::CALENDAR_TODAY_OUTLINED, size: 13.0, color: "var(--fg-muted)" }
                            "{event.date} · {rounds}"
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
