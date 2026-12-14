/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:58.144567
+ Revised: 	2026/12/14 21:10:49.100060
*/

//! The leader picker (`ui/leader_picker.py`): a bottom sheet with a search field, one dot per card colour (a leader
//! must have every chosen colour), a set dropdown and the matching leaders, most played first. Every opening starts
//! clean. A screen asks through [`Picker`]; the shell shows the sheet with [`LeaderPickerSheet`].

use dioxus::prelude::*;
use timtapper_catalog::{CARD_COLORS, Leader, LeaderFilter, LeaderStore, filter_leaders, set_codes};
use timtapper_i18n::{color_label, fill};

use timtapper_prefs::{PICKER_COLORS, PICKER_QUERY, PICKER_SET};

use crate::{IconView, LeaderRow, icons, use_appearance, use_services};

/// How many leaders the sheet lists before asking for a narrower search.
pub const MAX_RESULTS: usize = 60;

/// An open picker: its title and what a pick does.
#[derive(Clone, PartialEq)]
pub struct PickRequest {
    /// The sheet's title ("Your leader", "Opponent's leader").
    pub title: String,
    /// Runs with the picked leader; dismissing the sheet runs nothing.
    pub on_pick: Callback<Leader>,
}

/// Opens the picker. Provided once by the shell; read with [`use_picker`].
#[derive(Clone, Copy, PartialEq)]
pub struct Picker {
    open: Signal<Option<(u64, PickRequest)>>,
}

impl Picker {
    /// A closed picker.
    #[must_use]
    pub fn new() -> Self {
        Self {
            open: Signal::new(None),
        }
    }

    /// Opens the sheet for `request`, fresh: no search, colours or set from an earlier opening.
    pub fn open(mut self, request: PickRequest) {
        let opening = self.open.peek().as_ref().map_or(1, |(n, _)| n + 1);
        self.open.set(Some((opening, request)));
    }

    fn close(mut self) {
        self.open.set(None);
    }

    /// The open sheet's title, if one is open (for tests).
    #[cfg(feature = "test-hooks")]
    #[must_use]
    pub fn showing(&self) -> Option<String> {
        self.open.peek().as_ref().map(|(_, r)| r.title.clone())
    }

    /// Picks `leader` as a tap on its row would (for tests).
    #[cfg(feature = "test-hooks")]
    pub fn pick(self, leader: Leader) {
        let request = self.open.peek().as_ref().map(|(_, r)| r.clone());
        self.close();
        if let Some(request) = request {
            request.on_pick.call(leader);
        }
    }

    /// Dismisses the sheet as a tap outside it would (for tests).
    #[cfg(feature = "test-hooks")]
    pub fn dismiss(self) {
        self.close();
    }
}

impl Default for Picker {
    fn default() -> Self {
        Self::new()
    }
}

/// The app's [`Picker`].
///
/// # Panics
/// Outside the shell, which provides it.
#[must_use]
pub fn use_picker() -> Picker {
    use_context()
}

/// The open sheet, if any, over a dimmed screen; a tap outside it dismisses it.
#[component]
pub fn LeaderPickerSheet() -> Element {
    let picker = use_picker();
    let Some((opening, request)) = (picker.open)() else {
        return rsx! {};
    };
    rsx! {
        div { class: "scrim sheet-scrim", onclick: move |_| picker.close(),
            div { class: "sheet", role: "dialog", "aria-modal": "true", "data-testid": "leader-picker",
                onclick: move |e| e.stop_propagation(),
                span { class: "sheet-handle" }
                // a key counts only on the first node of an rsx block: its own block makes each opening a new body
                {rsx! { PickerBody { key: "{opening}", request } }}
            }
        }
    }
}

#[component]
fn PickerBody(request: PickRequest) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let picker = use_picker();
    let kept = |key: &str| services.settings.get(key).unwrap_or_default();
    let mut query = use_signal(|| kept(PICKER_QUERY));
    let mut colors = use_signal(|| {
        let joined = kept(PICKER_COLORS);
        joined
            .split(',')
            .filter(|c| CARD_COLORS.iter().any(|(name, _)| name == c))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    });
    let mut set_code = use_signal(|| kept(PICKER_SET));
    let settings = services.settings.clone();
    use_effect(move || {
        // the filters are remembered between openings and runs, as every filter is
        for (key, value) in [
            (PICKER_QUERY, query()),
            (PICKER_COLORS, colors().join(",")),
            (PICKER_SET, set_code()),
        ] {
            if let Err(e) = settings.set(key, &value) {
                tracing::warn!(key, error = %e, "leader picker filter not remembered");
            }
        }
    });
    let tr = |s: &str| appearance.tr(s);
    let leaders = services.read(LeaderStore::leaders).unwrap_or_else(|e| {
        tracing::error!(error = %e, "leaders unreadable for the picker");
        Vec::new()
    });
    let filter = LeaderFilter {
        query: query(),
        colors: colors(),
        set_code: Some(set_code()).filter(|s| !s.is_empty()),
    };
    let found = filter_leaders(&leaders, &filter);
    let total = found.len();
    let shown: Vec<Leader> = found.into_iter().take(MAX_RESULTS).cloned().collect();
    let on_pick = request.on_pick;
    let more = fill(
        &tr("{shown} of {total} leaders — search to find the rest"),
        &[("shown", &MAX_RESULTS.to_string()), ("total", &total.to_string())],
    );
    rsx! {
        h3 { class: "sheet-title", "{request.title}" }
        label { class: "field dense search",
            IconView { icon: icons::SEARCH, size: 20.0, color: "var(--fg-muted)" }
            input {
                r#type: "search",
                autofocus: true,
                placeholder: tr("Name, code or color"),
                "aria-label": tr("Name, code or color"),
                "data-testid": "leader-search",
                value: "{query}", // the search kept from the last opening
                oninput: move |e| query.set(e.value()),
            }
        }
        div { class: "color-filters", "data-testid": "color-filters",
            for (color, hex) in CARD_COLORS {
                {
                    let chosen = colors.read().iter().any(|c| c == color);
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
                            onclick: move |_| {
                                let mut picked = colors.write();
                                if let Some(at) = picked.iter().position(|c| c == color) {
                                    picked.remove(at);
                                } else {
                                    picked.push(color.to_owned());
                                }
                            },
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
        label { class: "field dense", "data-testid": "set-filter",
            span { class: "field-label", {tr("Set")} }
            select {
                "aria-label": tr("Set"),
                onchange: move |e| set_code.set(e.value()),
                option { value: "", {tr("All sets")} }
                for code in set_codes(&leaders) {
                    option { value: "{code}", "{code}" }
                }
            }
        }
        div { class: "leader-results", "data-testid": "leader-results",
            if shown.is_empty() {
                p { class: "text", style: "padding: 24px;", {tr("No leader matches")} }
            }
            for leader in shown {
                {
                    let picked = leader.clone();
                    let code = leader.code.clone();
                    rsx! {
                        button {
                            key: "{code}",
                            class: "leader-option",
                            "data-testid": "pick-{code}",
                            onclick: move |_| {
                                picker.close();
                                on_pick.call(picked.clone());
                            },
                            LeaderRow { leader, placeholder: "" }
                        }
                    }
                }
            }
            if total > MAX_RESULTS {
                p { class: "caption more-leaders", "data-testid": "more-leaders", "{more}" }
            }
        }
    }
}
