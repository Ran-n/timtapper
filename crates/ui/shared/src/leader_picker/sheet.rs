/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:25:28.866229
+ Revised: 	2026/12/22 19:32:23.020746
*/

//! The sheet on screen: its dialog, and one opening's body, which filters the catalogue as the person sets the
//! filters and hands a pick back. The controls are in `controls.rs`, the remembered filters in `memory.rs`.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_catalog::{Leader, LeaderFilter, LeaderStore, filter_leaders, set_codes};
use timtapper_events::StoreError;
use timtapper_i18n::fill;

use super::{
    MAX_RESULTS, PickRequest, PickScope, Picker,
    controls::{AllRow, ColorChips, Results, SearchField, SetSelect, StandIn},
    memory::{PickerFilters, use_picker_filters},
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
    let (on_pick, on_all) = use_picks(picker, filters, &request);
    let scoped = request.scope.is_some();
    let all_label = request.scope.as_ref().map(|s| s.all_label.clone());
    let stand_in = leaders.iter().find(|l| l.is_stand_in()).filter(|_| !scoped).cloned();
    let stand_in = stand_in.map(|l| in_words(l, &appearance));
    let found = offered(leaders, &filters.leader_filter(), request.scope.as_ref());
    let total = found.len();
    let shown: Vec<Leader> = found.into_iter().take(MAX_RESULTS).collect();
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
        if let Some(label) = all_label {
            AllRow { label, on_all }
        }
        Results { leaders: shown, more_text: more, total, on_pick,
            if let Some(leader) = stand_in {
                StandIn { leader, on_pick }
            }
        }
    }
}

/// The callbacks of a pick and of the "all" row: each closes the sheet and empties the search (its job is done); a
/// pick runs the request's action, the "all" row the scope's.
fn use_picks(picker: Picker, filters: PickerFilters, request: &PickRequest) -> (Callback<Leader>, Callback<()>) {
    let on_pick_action = request.on_pick.clone();
    let on_pick = use_callback(move |leader: Leader| {
        picker.close();
        filters.on_picked.call(());
        on_pick_action.run(leader);
    });
    let on_all_action = request.scope.as_ref().map(|s| s.on_all.clone());
    let on_all = use_callback(move |(): ()| {
        picker.close();
        filters.on_picked.call(());
        if let Some(action) = &on_all_action {
            action.run(());
        }
    });
    (on_pick, on_all)
}

/// The leaders the sheet offers: the catalogue as the filters narrow it, and as the request's scope limits it (a
/// filter offers only the leaders the person has played, so no stand-in).
fn offered(leaders: &[Leader], filter: &LeaderFilter, scope: Option<&PickScope>) -> Vec<Leader> {
    let mut found = filter_leaders(leaders, filter);
    found.retain(|l| !l.is_stand_in());
    if let Some(scope) = scope {
        found.retain(|l| scope.codes.contains(&l.code));
    }
    found.into_iter().cloned().collect()
}

#[cfg(test)]
mod tests {
    use timtapper_catalog::{Leader, LeaderFilter};
    use timtapper_events::StoreError;

    use super::{catalogue, offered};
    use crate::{Action, PickScope};

    fn leader(code: &str) -> Leader {
        Leader {
            id: 0,
            code: code.into(),
            name: code.into(),
            set_code: None,
            colors: Vec::new(),
        }
    }

    #[test]
    fn an_unreadable_catalogue_is_empty_and_its_sentence_is_shown() {
        let (leaders, notice) = catalogue(Err(StoreError::Database("disk".into())), |_| {
            "could not read".to_owned()
        });
        assert!(leaders.is_empty());
        assert_eq!(notice.as_deref(), Some("could not read"));
    }

    #[test]
    fn a_scoped_list_offers_only_its_codes_and_never_the_stand_in() {
        let leaders = [
            leader("OP01-001"),
            leader("OP05-060"),
            leader(timtapper_events::STAND_IN_CODE),
        ];
        let scope = PickScope {
            codes: vec!["OP05-060".into(), timtapper_events::STAND_IN_CODE.into()],
            all_label: "All leaders".into(),
            on_all: Action::new(|()| {}),
        };
        let offered = offered(&leaders, &LeaderFilter::default(), Some(&scope));
        let codes: Vec<&str> = offered.iter().map(|l| l.code.as_str()).collect();
        assert_eq!(codes, ["OP05-060"]);
    }

    #[test]
    fn an_unscoped_list_offers_every_leader_but_the_stand_in() {
        let leaders = [
            leader("OP01-001"),
            leader("OP05-060"),
            leader(timtapper_events::STAND_IN_CODE),
        ];
        assert_eq!(offered(&leaders, &LeaderFilter::default(), None).len(), 2);
    }

    #[test]
    fn a_readable_catalogue_shows_no_notice() {
        let (leaders, notice) = catalogue(Ok(Vec::new()), |_| "unused".to_owned());
        assert!(leaders.is_empty());
        assert!(notice.is_none());
    }
}
