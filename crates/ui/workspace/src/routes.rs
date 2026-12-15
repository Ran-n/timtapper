/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.918254
+ Revised: 	2026/12/15 15:01:57.873406
*/

//! The app's routes (the Python app's (1.5.0) `ui/app.py`): four tabs that replace one another, and above them an
//! event's screen and the Credits page (so Android's back button and the browser's return to the tab). `/` opens the
//! tab shown last.

use dioxus::prelude::*;
use timtapper_prefs::TAB;
use timtapper_ui_events::EventsTab;
use timtapper_ui_settings::{CreditsPage, SettingsTab};
use timtapper_ui_shared::use_services;
use timtapper_ui_simulator::SimulatorTab;

use crate::back::{BackFrom, BackHandler, Trail, back_arrow};
use crate::driver::DriverState;
use crate::scroll::ScrollPlace;
use crate::watch::RouteWatch;
use crate::{event_route::EventRoute, shell::TabShell, stats_route::StatsRoute};

/// Every screen, by path.
#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    // every screen sits in the watch layout, which records each route change (see `watch.rs`)
    #[layout(RouteWatch)]
    /// Opens the tab shown last.
    #[route("/")]
    Start {},
    #[layout(TabShell)]
        /// The events list.
        #[route("/events")]
        Events {},
        /// The stats.
        #[route("/stats")]
        Stats {},
        /// The rank simulator.
        #[route("/simulator")]
        Simulator {},
        /// Settings.
        #[route("/settings")]
        Settings {},
    #[end_layout]
    /// One event.
    #[route("/event/:id")]
    Event {
        /// The event's id.
        id: i64,
    },
    /// What the app uses that isn't Breren's, opened from Settings › About.
    #[route("/credits")]
    Credits {},
    #[end_layout]
    /// Anything else: the events list (it redirects, so it needs no record).
    #[route("/:..rest")]
    Unknown {
        /// The path's parts.
        rest: Vec<String>,
    },
}

/// One of the four tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// The events list.
    Events,
    /// The stats.
    Stats,
    /// The rank simulator.
    Simulator,
    /// Settings.
    Settings,
}

impl Tab {
    /// Every tab, in the navigation bar's order.
    pub const ALL: [Self; 4] = [Self::Events, Self::Stats, Self::Simulator, Self::Settings];

    /// The key the tab is remembered under.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Events => "events",
            Self::Stats => "stats",
            Self::Simulator => "simulator",
            Self::Settings => "settings",
        }
    }

    /// The tab remembered under `key`; the events list for anything else.
    #[must_use]
    pub fn from_key(key: Option<&str>) -> Self {
        Self::ALL
            .into_iter()
            .find(|t| Some(t.key()) == key)
            .unwrap_or(Self::Events)
    }

    /// The tab's route.
    #[must_use]
    pub fn route(self) -> Route {
        match self {
            Self::Events => Route::Events {},
            Self::Stats => Route::Stats {},
            Self::Simulator => Route::Simulator {},
            Self::Settings => Route::Settings {},
        }
    }

    /// The tab `route` shows, if it is one.
    #[must_use]
    pub fn of(route: &Route) -> Option<Self> {
        match route {
            Route::Events {} => Some(Self::Events),
            Route::Stats {} => Some(Self::Stats),
            Route::Simulator {} => Some(Self::Simulator),
            Route::Settings {} => Some(Self::Settings),
            _ => None,
        }
    }
}

#[component]
fn Start() -> Element {
    let services = use_services();
    let tab = Tab::from_key(services.settings.get(TAB).as_deref());
    // a redirect is a navigation, so it runs once after the first render, not on every render
    use_effect(move || {
        navigator().replace(tab.route());
    });
    rsx! {}
}

#[component]
fn Events() -> Element {
    rsx! { EventsTab {} }
}

#[component]
fn Stats() -> Element {
    rsx! { StatsRoute {} }
}

#[component]
fn Simulator() -> Element {
    rsx! { SimulatorTab {} }
}

#[component]
fn Settings() -> Element {
    rsx! { SettingsTab {} }
}

#[component]
fn Event(id: i64) -> Element {
    rsx! { EventRoute { id } }
}

#[component]
fn Credits() -> Element {
    let trail = use_context::<Signal<Trail>>();
    let parent = Route::Settings {};
    rsx! {
        CreditsPage { on_back: back_arrow(trail, parent.clone()) }
        BackHandler { from: BackFrom::Page { parent } }
        ScrollPlace {}
        DriverState {}
    }
}

#[component]
fn Unknown(rest: Vec<String>) -> Element {
    let path = rest.join("/");
    // a redirect is a navigation: once, after the first render
    use_effect(move || {
        tracing::warn!(path = %path, "no such screen, showing the events");
        navigator().replace(Route::Events {});
    });
    rsx! {}
}
