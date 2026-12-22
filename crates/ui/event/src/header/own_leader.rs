/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.300790
+ Revised: 	2026/12/22 19:32:24.359525
*/

//! Your leader with the event's record (`_header`'s "Playing" card); a tap opens the leader picker.

use dioxus::prelude::*;
use timtapper_events::{Event, EventChange};
use timtapper_stats::percent;
use timtapper_ui_shared::{
    Action, BigNumber, Caption, Card, LeaderRow, PickRequest, leader_of, rate_color, use_appearance, use_leaders,
    use_picker,
};

use crate::edits::Edits;

/// Your leader with the record; a tap opens the picker.
#[component]
pub fn OwnLeader(event: Event, edits: Edits) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let picker = use_picker();
    let tr = |s: &str| appearance.tr(s);
    let leader = event.leader.as_ref().map(|r| leader_of(r, &leaders));
    let record = event.record();
    let shown = if record.games() > 0 {
        record.label()
    } else {
        "—".to_owned()
    };
    let open = move |_| {
        let edits = edits.clone();
        picker.open(PickRequest {
            title: appearance.tr("Your leader"),
            scope: None,
            on_pick: Action::new(move |picked: timtapper_catalog::Leader| {
                edits.event(&EventChange {
                    leader: Some(Some(picked.code)),
                    ..EventChange::default()
                });
            }),
        });
    };
    rsx! {
        Card { class: "own-leader", testid: "own-leader", onclick: open,
            div { class: "own-leader-who",
                Caption { text: tr("Playing") }
                LeaderRow { leader, placeholder: tr("Tap to choose your leader") }
            }
            div { class: "own-leader-record",
                Caption { text: tr("Record") }
                BigNumber { value: shown, color: rate_color(record), size: 24.0 }
                if record.games() > 0 {
                    Caption { text: percent(record.win_rate()) }
                }
            }
        }
    }
}
