/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:25:28.866229
+ Revised: 	2026/12/22 19:22:10.772325
*/

//! The sheet on screen: its dialog, and one opening's body, which filters the catalogue as the person sets the
//! filters and hands a pick back. The controls are in `controls.rs`, the remembered filters in `memory.rs`.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_catalog::{Leader, LeaderStore, filter_leaders, set_codes};
use timtapper_events::StoreError;
use timtapper_i18n::fill;

use super::{
    MAX_RESULTS, PickRequest,
    controls::{ColorChips, Results, SearchField, SetSelect, StandIn},
    memory::use_picker_filters,
    use_picker,
};
use crate::{
    leaders::in_words,
    overlay::{focus_into, handle_key, restore_focus},
    read_error_sentence, use_appearance, use_services,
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
            // focusable as a whole: a click on the sheet's text focuses it, so its keys (Escape, Tab) still reach it
            tabindex: "-1",
            onclick: move |e| e.stop_propagation(),
            onmounted: move |_| focus_into(SHEET),
            onkeydown: move |e| handle_key(&e, SHEET, || picker.close()),
            span { class: "sheet-handle" }
            // a key counts only on the first node of an rsx block: its own block makes each opening a new body
            {rsx! { PickerBody { key: "{opening}", request } }}
        }
    }
}

/// The catalogue to pick from, and the sentence that says why it couldn't be read (logged, and shown in the sheet): an
/// empty list alone would look like no leaders at all.
fn catalogue(
    read: Result<Vec<Leader>, StoreError>,
    sentence: impl FnOnce(&StoreError) -> String,
) -> (Vec<Leader>, Option<String>) {
    match read {
        Ok(leaders) => (leaders, None),
        Err(e) => {
            tracing::error!(error = %e, "leaders unreadable for the picker");
            let notice = sentence(&e);
            (Vec::new(), Some(notice))
        }
    }
}

/// The catalogue as one opening reads it, and the notice if it couldn't be read.
type Snapshot = Rc<(Vec<Leader>, Option<String>)>;

/// One opening's body: the catalogue narrowed by the remembered filters, each change of which is remembered. The
/// catalogue is read once, when the sheet opens (a search keystroke or a store change redraws the body, not the read).
#[component]
fn PickerBody(request: PickRequest) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let picker = use_picker();
    let snapshot: Snapshot = use_hook(|| {
        let read = services.read(LeaderStore::leaders);
        Rc::new(catalogue(read, |e| appearance.with_tr(|tr| read_error_sentence(e, tr))))
    });
    let (leaders, notice) = (&snapshot.0, snapshot.1.clone());
    let codes = set_codes(leaders);
    let filters = use_picker_filters(services.settings.clone(), &codes);
    let on_pick = use_callback(move |leader: Leader| {
        picker.close();
        filters.on_picked.call(());
        request.on_pick.run(leader);
    });
    let stand_in = leaders.iter().find(|l| l.is_stand_in()).cloned();
    let stand_in = stand_in.map(|l| in_words(l, &appearance));
    let mut found = filter_leaders(leaders, &filters.leader_filter());
    found.retain(|l| !l.is_stand_in());
    let total = found.len();
    let shown: Vec<Leader> = found.into_iter().take(MAX_RESULTS).cloned().collect();
    let tr = |s: &str| appearance.tr(s);
    let more = fill(
        &tr("{shown} of {total} leaders — search to find the rest"),
        &[("shown", &MAX_RESULTS.to_string()), ("total", &total.to_string())],
    );
    rsx! {
        h3 { class: "sheet-title", id: "{SHEET}-title", "{request.title}" }
        if let Some(notice) = notice {
            p { class: "text error", role: "alert", "{notice}" }
        }
        SearchField { query: (filters.query)(), on_input: filters.on_input }
        ColorChips { colors: (filters.colors)(), on_toggle: filters.on_toggle }
        SetSelect { code: (filters.set_code)(), codes, on_change: filters.on_set }
        Results { leaders: shown, more_text: more, total, on_pick,
            if let Some(leader) = stand_in {
                StandIn { leader, on_pick }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use timtapper_events::StoreError;

    use super::catalogue;

    #[test]
    fn an_unreadable_catalogue_is_empty_and_its_sentence_is_shown() {
        let (leaders, notice) = catalogue(Err(StoreError::Database("disk".into())), |_| {
            "could not read".to_owned()
        });
        assert!(leaders.is_empty());
        assert_eq!(notice.as_deref(), Some("could not read"));
    }

    #[test]
    fn a_readable_catalogue_shows_no_notice() {
        let (leaders, notice) = catalogue(Ok(Vec::new()), |_| "unused".to_owned());
        assert!(leaders.is_empty());
        assert!(notice.is_none());
    }
}
