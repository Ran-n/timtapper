/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:21.920703
+ Revised: 	2026/12/25 00:04:29.006702
*/

//! The events behind a search field whose filter button opens the leader, type and set dropdowns in place (the Python
//! app's (1.5.0) `ui/events_view.py`'s `EventList`). The search and filters are remembered between runs; a picked
//! filter keeps the dropdowns open, so what narrows the list is always on screen.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_events::EventStore;
use timtapper_i18n::fill;
use timtapper_stats::Filters;
use timtapper_tcg_import::{decode_pairs, is_duplicate_half, possible_duplicates};
use timtapper_ui_shared::{
    EmptyState, FilterDropdowns, FilterScope, IconView, Reporter, SavedText, SettingsStore, icons, narrowed_events,
    remember_filters, remember_setting, remembered_filters, use_appearance, use_release_dates, use_saved_text,
    use_services, verbatim,
};

use crate::tile::{EventTile, Twin};

/// The search, the filters and the matching tiles.
#[component]
pub fn EventList(events: Vec<Event>) -> Element {
    let services = use_services();
    let settings = services.settings.clone();
    let filters = use_signal(|| remembered_filters(settings.as_ref(), FilterScope::Events));
    let open = use_signal(|| services.settings.get(timtapper_prefs::EVENTS_FILTERS_OPEN).as_deref() == Some("true"));
    let apply = use_apply(filters);
    let current = filters();
    let releases = use_release_dates();
    let shown: Vec<Event> = narrowed_events(&events, &current, &releases);
    rsx! {
        SearchRow { filters, open, apply }
        if open() || picked(&current) {
            FilterDropdowns { events: events.clone(), filters: current.clone(), on_change: apply }
        }
        Results {
            shown,
            total: events.len(),
            filters: current,
            on_clear: move |()| apply.call(Filters::default()),
        }
    }
}

/// The possible duplicates of the whole store, the ones the person didn't say are not the same (item 49).
fn duplicate_pairs(services: &timtapper_ui_shared::Services) -> Vec<(i64, i64)> {
    let not_same = decode_pairs(
        &services
            .settings
            .get(timtapper_prefs::TCG_PLUS_NOT_SAME)
            .unwrap_or_default(),
    );
    let events = services.read(|store| {
        store.events().unwrap_or_else(|error| {
            tracing::warn!(%error, "events unreadable: no possible duplicate is marked");
            Vec::new()
        })
    });
    possible_duplicates(&events, &not_same)
}

/// The tag an event's card shows: `Possible` when it is one half of a pair.
fn twin_of(pairs: &[(i64, i64)], id: i64) -> Twin {
    if is_duplicate_half(pairs, id) {
        Twin::Possible
    } else {
        Twin::None
    }
}

/// Whether a filter is picked (the filter button is off then, and the dropdowns stay open).
fn picked(filters: &Filters) -> bool {
    filters.own_leader.is_some() || filters.event_type.is_some() || filters.set_code.is_some()
}

/// The filters' change: remembered for the Events tab (a failure is told once), then shown.
fn use_apply(mut filters: Signal<Filters>) -> Callback<Filters> {
    let services = use_services();
    // taken in the screen's scope, so the callback can tell a failure without looking for the shell's contexts
    let reporter = Reporter::here();
    use_callback(move |next: Filters| {
        tracing::info!(filters = %next.for_log(), "events filtered");
        if let Err(why) = remember_filters(services.settings.as_ref(), FilterScope::Events, &next) {
            reporter.setting_not_saved("events filters", &why);
        }
        filters.set(next);
    })
}

/// The dropdowns' button: opens or closes them, and remembers which.
fn use_toggle(mut open: Signal<bool>) -> Callback<()> {
    let services = use_services();
    use_callback(move |()| {
        let next = !open();
        open.set(next);
        remember_setting(
            services.settings.as_ref(),
            timtapper_prefs::EVENTS_FILTERS_OPEN,
            if next { "true" } else { "false" },
        );
    })
}

/// The search field with its filter button, which opens the dropdowns; the button is off while a filter is picked,
/// since a picked filter keeps the dropdowns open.
#[component]
fn SearchRow(filters: Signal<Filters>, open: Signal<bool>, apply: Callback<Filters>) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let tr = |s: &str| appearance.tr(s);
    let toggle = use_toggle(open);
    let stored = remembered_filters(services.settings.as_ref(), FilterScope::Events).query;
    let saved = use_query_saver(stored, services.settings.clone());
    let current = filters();
    let picked = picked(&current);
    let expanded = open() || picked;
    rsx! {
        div { class: "search-row", "data-testid": "event-search-row",
            label { class: "field dense search",
                IconView { icon: icons::SEARCH, size: 20.0, color: "var(--fg-muted)" }
                input {
                    r#type: "search",
                    value: "{current.query}",
                    placeholder: tr("Search events"),
                    "aria-label": tr("Search events"),
                    "data-testid": "event-search",
                    // the search applies as it is typed, but is remembered when the person leaves the field (or the
                    // screen goes away with it typed): a write per key would be a write per keystroke
                    oninput: move |e| {
                        saved.typing(e.value());
                        filters.set(Filters { query: e.value(), ..filters() });
                    },
                    onchange: move |e| saved.keep(&e.value()),
                }
            }
            // at the limit while a filter is picked, like the other buttons that can't act: aria-disabled and dimmed, not
            // `disabled`, which would drop the focus; a tap then does nothing
            button {
                class: if picked { "icon-button picked at-limit" } else { "icon-button" },
                title: tr("Filters"),
                "aria-label": tr("Filters"),
                "aria-expanded": "{expanded}",
                "aria-disabled": "{picked}",
                "data-testid": "event-filter-toggle",
                onclick: move |_| if !picked { toggle.call(()) },
                IconView { icon: if expanded { icons::FILTER_LIST_OFF } else { icons::FILTER_LIST } }
            }
        }
    }
}

/// The search text's saver: the query is remembered for the Events tab, with the other filters as they are.
fn use_query_saver(stored: String, settings: Rc<dyn SettingsStore>) -> SavedText {
    // taken in the search's scope: the save can run as the screen goes away, when a notice is all that can be shown
    let reporter = Reporter::here();
    use_saved_text(
        stored,
        verbatim,
        Callback::new(move |query: String| {
            let scope = FilterScope::Events;
            let next = Filters {
                query,
                ..remembered_filters(settings.as_ref(), scope)
            };
            match remember_filters(settings.as_ref(), scope, &next) {
                Ok(()) => true,
                Err(why) => {
                    reporter.setting_not_saved("events filters", &why);
                    false
                }
            }
        }),
    )
}

/// The count of the events shown, and the events (or what to do when none match).
#[component]
fn Results(shown: Vec<Event>, total: usize, filters: Filters, on_clear: EventHandler<()>) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let pairs = duplicate_pairs(&services);
    let tr = |s: &str| appearance.tr(s);
    let of_total = if total == 1 {
        tr("{shown} of 1 event")
    } else {
        tr("{shown} of {total} events")
    };
    let count = fill(
        &of_total,
        &[("shown", &shown.len().to_string()), ("total", &total.to_string())],
    );
    rsx! {
        div { class: "event-results", "data-testid": "event-results",
            if filters.active() {
                span { class: "caption", "data-testid": "event-count", "{count}" }
            }
            if shown.is_empty() {
                EmptyState { icon: icons::SEARCH_OFF, title: tr("No events match"), body: tr("Try another search or filter.") }
                button { class: "text-button", "data-testid": "clear-filters", onclick: move |_| on_clear.call(()),
                    IconView { icon: icons::FILTER_LIST_OFF, size: 18.0 }
                    {tr("Clear filters")}
                }
            }
            for event in shown {
                EventTile { key: "{event.id}", twin: twin_of(&pairs, event.id), event }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_ui_shared::{
        FilterScope, remembered_filters,
        test_support::{Harness, Setup, render},
        use_services,
    };

    use timtapper_stats::Filters;

    use super::{SearchRow, use_apply, use_query_saver};

    /// A search typed and never left: the screen goes away with the text in the field.
    #[component]
    fn Typing() -> Element {
        let services = use_services();
        let saved = use_query_saver(String::new(), services.settings.clone());
        use_hook(move || saved.typing("treasure".into()));
        rsx! { "search" }
    }

    fn typing_page(setup: Setup) -> Element {
        rsx! { Harness { setup, Typing {} } }
    }

    /// The search row with a filter picked.
    #[component]
    fn PickedRow() -> Element {
        let filters = use_signal(|| Filters {
            own_leader: Some("OP01-001".into()),
            ..Filters::default()
        });
        let open = use_signal(|| false);
        let apply = use_apply(filters);
        rsx! { SearchRow { filters, open, apply } }
    }

    #[test]
    fn a_picked_filter_holds_the_toggle_at_its_limit_without_disabling_it() {
        let html = render(|| rsx! { Harness { setup: Setup::new(), PickedRow {} } });
        assert!(html.contains("data-testid=\"event-filter-toggle\""), "{html}");
        assert!(!html.contains(" disabled"), "{html}");
        assert!(html.contains("aria-disabled=\"true\""), "{html}");
        assert!(html.contains("icon-button picked at-limit"), "{html}");
    }

    #[test]
    fn a_search_typed_and_left_with_the_screen_is_remembered() {
        let setup = Setup::new();
        let settings = setup.settings.clone();
        let mut dom = VirtualDom::new_with_props(typing_page, setup);
        dom.rebuild_in_place();
        drop(dom);
        assert_eq!(
            remembered_filters(settings.as_ref(), FilterScope::Events).query,
            "treasure"
        );
    }
}
