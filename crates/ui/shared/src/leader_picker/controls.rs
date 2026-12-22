/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.369441
+ Revised: 	2026/12/22 20:20:20.427092
*/

//! The sheet's controls, each drawn from the values and callbacks its [`super::sheet`] body gives it: the search
//! field, the colour chips, the set dropdown and the list of leaders.

use dioxus::prelude::*;
use timtapper_catalog::{CARD_COLORS, Leader};
use timtapper_i18n::color_label;

use super::MAX_RESULTS;
use crate::{IconView, LeaderRow, icons, use_appearance};

/// The search field, on the text the person has typed.
#[component]
pub(super) fn SearchField(query: String, on_input: Callback<String>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        label { class: "field dense search",
            IconView { icon: icons::SEARCH, size: 20.0, color: "var(--fg-muted)" }
            input {
                r#type: "search",
                autofocus: true,
                placeholder: tr("Name, code or color"),
                "aria-label": tr("Name, code or color"),
                "data-testid": "leader-search",
                value: "{query}",
                oninput: move |e| on_input.call(e.value()),
            }
        }
    }
}

/// One dot per card colour; a chosen one is pressed (`aria-pressed`) and has a check.
#[component]
pub(super) fn ColorChips(colors: Vec<String>, on_toggle: Callback<String>) -> Element {
    let appearance = use_appearance();
    rsx! {
        div { class: "color-filters", "data-testid": "color-filters",
            for (color, hex) in CARD_COLORS {
                {
                    let chosen = colors.iter().any(|c| c == color);
                    let check = if color == "Yellow" { "#000000" } else { "#ffffff" };
                    let label = appearance.with_tr(|t| color_label(t, color));
                    rsx! {
                        button {
                            key: "{color}",
                            class: if chosen { "color-dot chosen" } else { "color-dot" },
                            title: "{label}",
                            "aria-label": "{label}",
                            "aria-pressed": "{chosen}",
                            "data-testid": "color-{color}",
                            onclick: move |_| on_toggle.call(color.to_owned()),
                            span { class: "dot", background: "{hex}",
                                if chosen {
                                    IconView { icon: icons::CHECK, size: 16.0, color: "{check}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The set dropdown, on the set chosen ("" for all sets).
#[component]
pub(super) fn SetSelect(code: String, codes: Vec<String>, on_change: Callback<String>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        label { class: "field dense", "data-testid": "set-filter",
            span { class: "field-label", {tr("Set")} }
            select {
                "aria-label": tr("Set"),
                onchange: move |e| on_change.call(e.value()),
                option { value: "", selected: code.is_empty(), {tr("All sets")} }
                for set in codes {
                    option { value: "{set}", selected: set == code, "{set}" }
                }
            }
        }
    }
}

/// The stand-in leader, under the list whatever the filters say: what to pick while the real one isn't listed.
#[component]
pub(super) fn StandIn(leader: Leader, on_pick: Callback<Leader>) -> Element {
    let appearance = use_appearance();
    let picked = leader.clone();
    rsx! {
        div { class: "stand-in",
            p { class: "caption", {appearance.tr("Not listed yet? Pick this one and change it later.")} }
            button {
                class: "leader-option",
                "data-testid": "stand-in-leader",
                onclick: move |_| on_pick.call(picked.clone()),
                LeaderRow { leader, placeholder: "" }
            }
        }
    }
}

/// What [`Results`] lists.
#[derive(Props, Clone, PartialEq)]
pub(super) struct ResultsProps {
    /// The matching leaders, at most [`MAX_RESULTS`].
    leaders: Vec<Leader>,
    /// The note that says how many were left out.
    more_text: String,
    /// How many match.
    total: usize,
    on_pick: Callback<Leader>,
    /// What follows the list, in the same scroll.
    children: Element,
}

/// The matching leaders, each a button that picks it; a note says how many were left out.
#[component]
pub(super) fn Results(props: ResultsProps) -> Element {
    let ResultsProps {
        leaders,
        more_text,
        total,
        on_pick,
        children,
    } = props;
    let appearance = use_appearance();
    rsx! {
        div { class: "leader-results", "data-testid": "leader-results",
            if leaders.is_empty() {
                p { class: "text", style: "padding: 24px;", {appearance.tr("No leader matches")} }
            }
            for leader in leaders {
                {
                    let picked = leader.clone();
                    let code = leader.code.clone();
                    rsx! {
                        button {
                            key: "{code}",
                            class: "leader-option",
                            "data-testid": "pick-{code}",
                            onclick: move |_| on_pick.call(picked.clone()),
                            LeaderRow { leader, placeholder: "" }
                        }
                    }
                }
            }
            if total > MAX_RESULTS {
                p { class: "caption more-leaders", "data-testid": "more-leaders", "{more_text}" }
            }
            {children}
        }
    }
}

/// The "all" row a filter's picker shows first: tapping it clears the filter.
#[component]
pub(super) fn AllRow(label: String, on_all: Callback<()>) -> Element {
    rsx! {
        button {
            class: "leader-option all-leaders",
            "data-testid": "all-leaders",
            onclick: move |_| on_all.call(()),
            span { class: "all-leaders-label", "{label}" }
        }
    }
}
