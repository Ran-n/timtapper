/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.920703
+ Revised: 	2026/12/15 11:21:01.003732
*/

//! The events behind a search field whose filter button opens the leader, type and set dropdowns in place
//! (`ui/events_view.py`'s `EventList`). The search and filters are remembered between runs; a picked filter keeps
//! the dropdowns open, so what narrows the list is always on screen.

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_i18n::fill;
use timtapper_stats::{Filters, filter_events};
use timtapper_ui_shared::{
    EmptyState, FilterDropdowns, FilterScope, IconView, Reporter, icons, remember_filters, remember_setting,
    remembered_filters, use_appearance, use_services,
};

use crate::tile::EventTile;

/// The search, the filters and the matching tiles.
#[component]
pub fn EventList(events: Vec<Event>) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let settings = services.settings.clone();
    let mut filters = use_signal(|| remembered_filters(settings.as_ref(), FilterScope::Events));
    let mut open =
        use_signal(|| services.settings.get(timtapper_prefs::EVENTS_FILTERS_OPEN).as_deref() == Some("true"));
    let tr = |s: &str| appearance.tr(s);
    // taken in the screen's scope, so the filter callback can tell a failure without looking for the shell's contexts
    let reporter = Reporter::here();
    let apply = {
        let settings = services.settings.clone();
        use_callback(move |next: Filters| {
            tracing::info!(filters = %next.for_log(), "events filtered");
            if let Err(why) = remember_filters(settings.as_ref(), FilterScope::Events, &next) {
                reporter.setting_not_saved("events filters", &why);
            }
            filters.set(next);
        })
    };
    let current = filters();
    let picked = current.own_leader.is_some() || current.event_type.is_some() || current.set_code.is_some();
    let shows_dropdowns = open() || picked;
    let toggle = {
        let settings = services.settings.clone();
        move |_| {
            let next = !open();
            open.set(next);
            remember_setting(
                settings.as_ref(),
                timtapper_prefs::EVENTS_FILTERS_OPEN,
                if next { "true" } else { "false" },
            );
        }
    };
    let shown: Vec<Event> = filter_events(&events, &current).into_iter().cloned().collect();
    let count = fill(
        &tr("{shown} of {total} events"),
        &[
            ("shown", &shown.len().to_string()),
            ("total", &events.len().to_string()),
        ],
    );
    let query = current.query.clone();
    rsx! {
        div { class: "search-row", "data-testid": "event-search-row",
            label { class: "field dense search",
                IconView { icon: icons::SEARCH, size: 20.0, color: "var(--fg-muted)" }
                input {
                    r#type: "search",
                    value: "{query}",
                    placeholder: tr("Search events"),
                    "aria-label": tr("Search events"),
                    "data-testid": "event-search",
                    oninput: move |e| apply.call(Filters { query: e.value(), ..filters() }),
                }
            }
            button {
                class: if picked { "icon-button picked" } else { "icon-button" },
                title: tr("Filters"),
                "aria-label": tr("Filters"),
                "aria-expanded": "{shows_dropdowns}",
                disabled: picked,
                "data-testid": "event-filter-toggle",
                onclick: toggle,
                IconView { icon: if shows_dropdowns { icons::FILTER_LIST_OFF } else { icons::FILTER_LIST } }
            }
        }
        if shows_dropdowns {
            FilterDropdowns { events: events.clone(), filters: current.clone(), on_change: apply }
        }
        div { class: "event-results", "data-testid": "event-results",
            if current.active() {
                span { class: "caption", "data-testid": "event-count", "{count}" }
            }
            if shown.is_empty() {
                EmptyState { icon: icons::SEARCH_OFF, title: tr("No events match"), body: tr("Try another search or filter.") }
                button { class: "text-button", "data-testid": "clear-filters", onclick: move |_| apply.call(Filters::default()),
                    IconView { icon: icons::FILTER_LIST_OFF, size: 18.0 }
                    {tr("Clear filters")}
                }
            }
            for event in shown {
                EventTile { key: "{event.id}", event }
            }
        }
    }
}
