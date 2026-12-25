/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:33:12.233903
+ Revised: 	2026/12/25 18:00:02.987322
*/

//! The tools above a list of records (the matchups, the opponents): a search, the order, and the fewest matches a row
//! needs. The order and the minimum are remembered for each list; the search lasts for the visit, as it can be a
//! person's name.

use dioxus::prelude::*;
use timtapper_i18n::{Translate, fill, to_translate};
use timtapper_prefs::{STATS_MATCHUPS_MIN, STATS_MATCHUPS_ORDER, STATS_OPPONENTS_MIN, STATS_OPPONENTS_ORDER};
use timtapper_stats::{Listing, Order};
use timtapper_ui_shared::{
    Dropdown, EmptyState, IconView, SettingsStore, icons, pill_class, remember_setting, use_appearance, use_services,
};

/// The minimums offered besides "any".
const MINIMUMS: [usize; 4] = [2, 3, 5, 10];

/// Which list the tools are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    /// Your record against each leader.
    Matchups,
    /// Your record against each person.
    Opponents,
}

impl ListKind {
    const fn order_key(self) -> &'static str {
        match self {
            Self::Matchups => STATS_MATCHUPS_ORDER,
            Self::Opponents => STATS_OPPONENTS_ORDER,
        }
    }

    const fn minimum_key(self) -> &'static str {
        match self {
            Self::Matchups => STATS_MATCHUPS_MIN,
            Self::Opponents => STATS_OPPONENTS_MIN,
        }
    }

    /// A matchup doesn't know its newest match, so its list has no such order.
    fn orders(self) -> impl Iterator<Item = Order> {
        Order::ALL
            .into_iter()
            .filter(move |order| self == Self::Opponents || *order != Order::Recent)
    }

    const fn search(self) -> &'static str {
        match self {
            Self::Matchups => to_translate("Search leaders"),
            Self::Opponents => to_translate("Search opponents"),
        }
    }
}

/// How the list was left: its order and minimum, with nothing searched. A value that no longer reads is the default.
pub fn kept_listing(settings: &dyn SettingsStore, kind: ListKind) -> Listing {
    let order = settings
        .get(kind.order_key())
        .and_then(|key| Order::from_key(&key))
        .filter(|order| kind.orders().any(|offered| offered == *order));
    let at_least = settings
        .get(kind.minimum_key())
        .and_then(|text| text.parse().ok())
        .filter(|least| MINIMUMS.contains(least));
    Listing {
        query: String::new(),
        at_least: at_least.unwrap_or_default(),
        order: order.unwrap_or_default(),
    }
}

const fn order_label(order: Order) -> &'static str {
    match order {
        Order::MostPlayed => to_translate("Most played"),
        Order::BestRate => to_translate("Best win rate"),
        Order::WorstRate => to_translate("Worst win rate"),
        Order::Recent => to_translate("Most recent"),
    }
}

/// The minimums as options, "any" first.
fn minimums(tr: Translate<'_>) -> Vec<(String, String)> {
    let at_least = |n: usize| fill(&tr("{count}+ matches"), &[("count", &n.to_string())]);
    std::iter::once(("0".to_owned(), tr("Any number of matches")))
        .chain(MINIMUMS.map(|n| (n.to_string(), at_least(n))))
        .collect()
}

/// The search field, the order and the minimum.
#[component]
pub fn ListTools(kind: ListKind, listing: Signal<Listing>) -> Element {
    let appearance = use_appearance();
    let mut listing = listing;
    let label = kind.search();
    let search = appearance.tr(label);
    rsx! {
        label { class: "field dense search",
            IconView { icon: icons::SEARCH, size: 20.0, color: "var(--fg-muted)" }
            input { r#type: "search", value: "{listing.read().query}", placeholder: "{search}", "aria-label": "{search}",
                "data-testid": "list-search",
                oninput: move |e| listing.write().query = e.value(),
            }
        }
        div { class: "pills",
            OrderField { kind, listing }
            MinimumField { kind, listing }
        }
    }
}

/// The order's pill.
#[component]
fn OrderField(kind: ListKind, listing: Signal<Listing>) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let mut listing = listing;
    let options = kind
        .orders()
        .map(|order| {
            let label = order_label(order);
            (order.key().to_owned(), appearance.tr(label))
        })
        .collect();
    let order = listing.read().order;
    let label = order_label(order);
    let resting = (order == Order::default()).then(|| appearance.tr(label));
    rsx! {
        Dropdown { label: appearance.tr("Sort by"), value: order.key().to_owned(), options, testid: "list-order",
            class: pill_class(resting.as_deref()), resting,
            on_change: move |key: String| {
                remember_setting(services.settings.as_ref(), kind.order_key(), &key);
                listing.write().order = Order::from_key(&key).unwrap_or_default();
            },
        }
    }
}

/// The minimum's pill.
#[component]
fn MinimumField(kind: ListKind, listing: Signal<Listing>) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let mut listing = listing;
    let options = appearance.with_tr(|tr| minimums(tr));
    let at_least = listing.read().at_least;
    let resting = (at_least == 0).then(|| appearance.tr("Minimum matches"));
    rsx! {
        Dropdown { label: appearance.tr("Minimum matches"), value: at_least.to_string(), options, testid: "list-minimum",
            class: pill_class(resting.as_deref()), resting,
            on_change: move |least: String| {
                remember_setting(services.settings.as_ref(), kind.minimum_key(), &least);
                listing.write().at_least = least.parse().unwrap_or_default();
            },
        }
    }
}

/// What the list shows when its own search and minimum leave nothing: that, and a way back.
#[component]
pub fn NothingListed(kind: ListKind, listing: Signal<Listing>) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let mut listing = listing;
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        EmptyState { icon: icons::SEARCH_OFF, title: tr("Nothing matches"), body: tr("Try another search or fewer matches.") }
        div { class: "centered",
            button { class: "text-button", "data-testid": "list-clear",
                onclick: move |_| {
                    remember_setting(services.settings.as_ref(), kind.minimum_key(), "");
                    let order = listing.read().order;
                    listing.set(Listing { order, ..Listing::default() });
                },
                {tr("Show all")}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use timtapper_ui_shared::test_support::Setup;

    use super::{ListKind, Listing, Order, STATS_MATCHUPS_ORDER, SettingsStore as _, kept_listing};

    #[test]
    fn each_list_keeps_its_own_order_and_minimum() {
        let settings = Setup::new().settings;
        let kept = |kind| kept_listing(settings.as_ref(), kind);
        assert_eq!(kept(ListKind::Opponents), Listing::default(), "a first run");
        settings.set(ListKind::Opponents.order_key(), "recent").expect("kept");
        settings.set(ListKind::Opponents.minimum_key(), "3").expect("kept");
        let opponents = kept(ListKind::Opponents);
        assert_eq!((opponents.order, opponents.at_least), (Order::Recent, 3));
        assert_eq!(kept(ListKind::Matchups), Listing::default());
    }

    #[test]
    fn a_value_the_list_does_not_offer_is_the_default() {
        let settings = Setup::new().settings;
        settings.set(STATS_MATCHUPS_ORDER, "recent").expect("kept");
        settings.set(ListKind::Matchups.minimum_key(), "7").expect("kept");
        assert_eq!(kept_listing(settings.as_ref(), ListKind::Matchups), Listing::default());
    }
}
