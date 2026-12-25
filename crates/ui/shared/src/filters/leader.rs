/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:32:17.664290
+ Revised: 	2026/12/25 18:00:00.869047
*/

//! Your leader's filter field: a button, with the chosen leader's portrait, that opens the leader picker (the same
//! sheet an event's leader is picked with) limited to the leaders the person has played.

use dioxus::prelude::*;
use timtapper_catalog::Leader;

use super::{Filters, pill_class};
use crate::{Action, LeaderPortrait, PickRequest, PickScope, use_appearance, use_leaders, use_picker};

/// Your leader's field. A tap opens the picker over the leaders the person has played; its "All leaders" row clears
/// the filter, and dismissing the sheet changes nothing.
#[component]
pub(super) fn LeaderField(codes: Vec<String>, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let appearance = use_appearance();
    let leaders = use_leaders();
    let picker = use_picker();
    let tr = |s: &str| appearance.tr(s);
    let picked_leader = filters.own_leader.as_ref().and_then(|c| leaders.get(c)).cloned();
    let name = match filters.own_leader.as_ref() {
        None => tr("All leaders"),
        Some(code) => leaders.get(code).map_or_else(|| code.clone(), Leader::label),
    };
    let resting = filters.own_leader.is_none().then(|| tr("Your leader"));
    let class = pill_class(resting.as_deref());
    let shown = resting.unwrap_or_else(|| name.clone());
    let (title, all_label) = (tr("Your leader"), tr("All leaders"));
    rsx! {
        button { r#type: "button", class: "field dense leader-field {class}", "data-testid": "filter-leader",
            "aria-label": "{title}: {name}",
            "aria-haspopup": "dialog",
            onclick: move |_| {
                let request = leader_request((&title, &all_label), &codes, &filters, on_change);
                picker.open(request);
            },
            if let Some(leader) = picked_leader {
                LeaderPortrait { leader, size: 24.0 }
            }
            span { class: "leader-field-name", "{shown}" }
            span { class: "field-chevron", "aria-hidden": "true" }
        }
    }
}

/// The picker's request for the leader filter: a pick sets the filter to that leader, the "all" row clears it.
fn leader_request(
    (title, all_label): (&str, &str),
    codes: &[String],
    filters: &Filters,
    on_change: EventHandler<Filters>,
) -> PickRequest {
    let (keep_for_pick, keep_for_all) = (filters.clone(), filters.clone());
    PickRequest {
        title: title.to_owned(),
        on_pick: Action::new(move |leader: Leader| {
            on_change.call(Filters {
                own_leader: Some(leader.code),
                ..keep_for_pick.clone()
            });
        }),
        scope: Some(PickScope {
            codes: codes.to_vec(),
            all_label: all_label.to_owned(),
            on_all: Action::new(move |()| {
                on_change.call(Filters {
                    own_leader: None,
                    ..keep_for_all.clone()
                });
            }),
        }),
    }
}
