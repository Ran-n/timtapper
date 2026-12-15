/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:25:28.866229
+ Revised: 	2026/12/15 13:00:50.221917
*/

//! The sheet on screen: its dialog, and one opening's body, which filters the catalogue as the person sets the
//! filters and hands a pick back. The controls are in `controls.rs`, the remembered filters in `memory.rs`.

use dioxus::prelude::*;
use timtapper_catalog::{Leader, LeaderStore, filter_leaders, set_codes};
use timtapper_i18n::fill;

use super::{
    MAX_RESULTS, PickRequest,
    controls::{ColorChips, Results, SearchField, SetSelect},
    memory::use_picker_filters,
    use_picker,
};
use crate::{
    overlay::{focus_into, handle_key, restore_focus},
    use_appearance, use_services,
};

/// The sheet's element id: its focus rules and its title are named from it.
const SHEET: &str = "leader-picker-sheet";

/// The open sheet, if any, over a dimmed screen; a tap outside it dismisses it.
#[component]
pub fn LeaderPickerSheet() -> Element {
    let picker = use_picker();
    let Some((opening, request)) = (picker.open)() else {
        return rsx! {};
    };
    rsx! {
        div { class: "scrim sheet-scrim", onclick: move |_| picker.close(),
            Sheet { opening, request }
        }
    }
}

/// One opening of the sheet, mounted only while it is open: focus moves in on mount and returns when it goes.
#[component]
fn Sheet(opening: u64, request: PickRequest) -> Element {
    let picker = use_picker();
    use_drop(|| restore_focus(SHEET));
    rsx! {
        div {
            class: "sheet",
            id: SHEET,
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "{SHEET}-title",
            "data-testid": "leader-picker",
            onclick: move |e| e.stop_propagation(),
            onmounted: move |_| focus_into(SHEET),
            onkeydown: move |e| handle_key(&e, SHEET, || picker.close()),
            span { class: "sheet-handle" }
            // a key counts only on the first node of an rsx block: its own block makes each opening a new body
            {rsx! { PickerBody { key: "{opening}", request } }}
        }
    }
}

/// One opening's body: the catalogue narrowed by the remembered filters, each change of which is remembered.
#[component]
fn PickerBody(request: PickRequest) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let picker = use_picker();
    let leaders = services.read(LeaderStore::leaders).unwrap_or_else(|e| {
        tracing::error!(error = %e, "leaders unreadable for the picker");
        Vec::new()
    });
    let codes = set_codes(&leaders);
    let filters = use_picker_filters(services.settings.clone(), &codes);
    let on_pick = use_callback(move |leader: Leader| {
        picker.close();
        request.on_pick.call(leader);
    });
    let found = filter_leaders(&leaders, &filters.leader_filter());
    let total = found.len();
    let shown: Vec<Leader> = found.into_iter().take(MAX_RESULTS).cloned().collect();
    let tr = |s: &str| appearance.tr(s);
    let more = fill(
        &tr("{shown} of {total} leaders — search to find the rest"),
        &[("shown", &MAX_RESULTS.to_string()), ("total", &total.to_string())],
    );
    rsx! {
        h3 { class: "sheet-title", id: "{SHEET}-title", "{request.title}" }
        SearchField { query: (filters.query)(), on_input: filters.on_input }
        ColorChips { colors: (filters.colors)(), on_toggle: filters.on_toggle }
        SetSelect { code: (filters.set_code)(), codes, on_change: filters.on_set }
        Results { leaders: shown, more_text: more, total, on_pick }
    }
}
