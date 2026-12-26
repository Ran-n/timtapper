/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 02:00:25.229046
+ Revised: 	2026/12/26 02:25:15.927667
*/

//! The event menu's "Merge with an event I added by hand…" (item 49): an imported event's menu lists the hand-made events
//! of its day (the same ranking as item 48's question), each with Merge (the imported copy goes into the hand-made event,
//! which keeps its id) and Not the same (remembered, so the tag goes and the pair is not offered again).

use std::{collections::BTreeSet, rc::Rc};

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_events::{Event, EventStore};
use timtapper_i18n::fill;
use timtapper_prefs::TCG_PLUS_NOT_SAME;
use timtapper_tcg_import::{decode_pairs, encode_pairs, rank_candidates};
use timtapper_ui_shared::{InFlight, Services, move_rounds, use_appearance, use_notifier, use_services};

use crate::merge::facts_line;
use crate::port::port;

/// The hand-made events a TCG+ copy may be, best first (item 48's ranking); none when the event isn't a TCG+ one.
fn candidates_of(services: &Services, imported_id: i64) -> Vec<Event> {
    services.read(|store| {
        let Ok(copy) = store.event(imported_id) else {
            return Vec::new();
        };
        let Some(mapped) = copy.to_imported() else {
            return Vec::new();
        };
        let manuals = store.events().unwrap_or_default();
        rank_candidates(&mapped, &manuals)
    })
}

/// The panel under the event's top bar: the hand-made candidates and what the person picks.
#[component]
pub fn MergeCopyPanel(imported_id: i64, on_done: Callback<i64>) -> Element {
    if port().is_none() {
        return rsx! {};
    }
    let appearance = use_appearance();
    let services = use_services();
    let options = candidates_of(&services, imported_id);
    rsx! {
        section { class: "merge-copy", "data-testid": "merge-copy",
            h2 { {appearance.tr("Merge with an event I added by hand")} }
            if options.is_empty() {
                p { class: "caption", "data-testid": "merge-copy-none", {appearance.tr("No event you added by hand is on the same day.")} }
            }
            for option in options {
                MergeOption { key: "{option.id}", imported_id, option, on_done }
            }
        }
    }
}

/// One candidate: its name, day, leader and rounds, with Merge and Not the same.
#[component]
fn MergeOption(imported_id: i64, option: Event, on_done: Callback<i64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let leader = option.leader.as_ref().map(|leader| leader.code.as_str());
    let rounds = fill(
        &appearance.tr("Rounds: {count}"),
        &[("count", &option.rounds.len().to_string())],
    );
    let facts = facts_line(&option.date, leader, &rounds);
    let target = option.id;
    let title = option.name.clone();
    let merge_port = Rc::clone(&port);
    let merge_services = services.clone();
    let busy = InFlight::new(use_signal(|| false));
    let merge = move |_| {
        // a second click would merge a copy that is gone by then, and say the merge failed
        let Some(claim) = busy.claim() else {
            return;
        };
        let port = Rc::clone(&merge_port);
        let services = merge_services.clone();
        let title = title.clone();
        spawn_forever(async move {
            let _claim = claim;
            match port.merge_copy(imported_id, target).await {
                Ok(id) => {
                    move_rounds(services.settings.as_ref(), imported_id, id);
                    services.refresh();
                    notifier.info(fill(&appearance.tr("Merged into {title}"), &[("title", &title)]));
                    tracing::info!(id, "TCG+ copy merged from the event menu");
                    on_done.call(id);
                }
                Err(reason) => notifier.error(appearance.with_tr(|tr| reason.label(tr))),
            }
        });
    };
    let not_same = move |_| {
        let remembered = services.settings.get(TCG_PLUS_NOT_SAME).unwrap_or_default();
        let mut pairs: BTreeSet<(i64, i64)> = decode_pairs(&remembered);
        pairs.insert((imported_id, target));
        match services.settings.set(TCG_PLUS_NOT_SAME, &encode_pairs(&pairs)) {
            Ok(()) => services.refresh(),
            Err(why) => notifier.error(why),
        }
    };
    rsx! {
        div { class: "merge-option", "data-testid": "merge-option",
            span { class: "title", "{option.name}" }
            span { class: "facts", "{facts}" }
            div { class: "buttons",
                button { class: "tonal-button", "data-testid": "merge-copy-not-same", onclick: not_same,
                    {appearance.tr("Not the same")}
                }
                button { class: "filled-button", "data-testid": "merge-copy-go", onclick: merge, {appearance.tr("Merge")} }
            }
        }
    }
}

/// The Undo of an event-menu merge, shown inline on the screen the merge landed on until the person leaves it. It does
/// what From TCG+'s Undo does: both events are put back as they were. `on_undone` runs once they are back.
#[component]
pub fn UndoCopyMerge(on_undone: Callback<()>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let undo = move |_| {
        let port = Rc::clone(&port);
        let services = services.clone();
        spawn_forever(async move {
            match port.undo_link().await {
                Ok(()) => {
                    services.refresh();
                    tracing::info!("TCG+ copy merge undone from the event screen");
                    on_undone.call(());
                }
                Err(reason) => notifier.error(appearance.with_tr(|tr| reason.label(tr))),
            }
        });
    };
    rsx! {
        button { class: "tonal-button", "data-testid": "event-undo-merge", onclick: undo,
            {appearance.tr("Undo merge")}
        }
    }
}
