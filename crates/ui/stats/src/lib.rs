/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.037789
+ Revised: 	2026/12/25 18:00:02.677649
*/

//! The Stats tab (the Python app's (1.5.0) `ui/stats_view.py`): the filters of the Events tab (remembered apart), the
//! summary, the matchups and the opponents, each a view of its own behind one switch (one long page hid the opponents
//! under every leader faced), and the buttons that share the summary and matchups cards with the scope in words. With no games the numbers show dashes and sharing is off.

mod matchups;
mod opponents;
mod scope;
mod summary;
mod tools;
mod views;

use std::rc::Rc;

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_events::EventStore;
use timtapper_stats::{Filters, Matchup, matchups, summarize};
use timtapper_ui_shared::{
    FailureOnce, FilterDropdowns, FilterScope, IconView, InFlight, ReadError, Reporter, StatsCardKind,
    StatsCardRequest, events_shown, hand_over, icons, narrowed_events, read_error_sentence, remember_filters,
    remembered_filters, use_appearance, use_leaders, use_release_dates, use_services,
};

pub use opponents::OpponentsSection;
pub use scope::scope_label;

use crate::{
    matchups::MatchupList,
    summary::SummaryTiles,
    views::{View, ViewSwitch, kept_view},
};

/// The Stats tab's stylesheet; the shell loads it up front, so the tab never shows unstyled.
pub const STATS_CSS: Asset = asset!("/assets/stats.css");

/// The Stats tab's body. `on_open` opens an event by its id (a tap on one of a person's rounds).
#[component]
pub fn StatsTab(on_open: Callback<i64>) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let leaders = use_leaders();
    let releases = use_release_dates();
    let settings = services.settings.clone();
    let filters = use_signal(|| remembered_filters(settings.as_ref(), FilterScope::Stats));
    let apply = use_stats_apply(filters);
    let view = use_signal(|| kept_view(settings.as_ref()));
    let failures: Rc<FailureOnce> = use_hook(Rc::default);
    let read = services.read(EventStore::events);
    if let Some(error) = failures.record(&read) {
        tracing::error!(error = %error, "events unreadable");
    }
    let events = match read {
        Ok(events) => events,
        Err(e) => {
            let sentence = appearance.with_tr(|t| read_error_sentence(&e, t));
            return rsx! { ReadError { sentence } };
        }
    };
    let current = filters();
    let shown = narrowed_events(&events, &current, &releases);
    let summary = summarize(&shown, &current);
    let table = matchups(&shown, &current);
    let has_games = summary.record.games() > 0;
    let scope = appearance.with_tr(|t| scope_label(&current, &leaders, t));
    let card = |kind: StatsCardKind| StatsCardRequest {
        kind,
        events: shown.clone(),
        filters: current.clone(),
        scope: scope.clone(),
        lang: (appearance.lang)(),
    };
    rsx! {
        document::Stylesheet { href: STATS_CSS }
        ViewSwitch { view }
        FilterDropdowns { events: events.clone(), filters: current.clone(), on_change: apply }
        if current.active() {
            Coverage { shown: shown.len(), total: events.len() }
        }
        match view() {
            View::Overview => rsx! {
                SummaryTiles { summary }
                ShareCard { kind: StatsCardKind::Summary, request: has_games.then(|| card(StatsCardKind::Summary)) }
            },
            View::Matchups => rsx! {
                MatchupsView { matchups: table, request: has_games.then(|| card(StatsCardKind::Matchups)) }
            },
            View::Opponents => rsx! {
                OpponentsSection { events: shown.clone(), filters: current.clone(), on_open }
            },
        }
    }
}

/// How many of the events the filters keep.
#[component]
fn Coverage(shown: usize, total: usize) -> Element {
    let appearance = use_appearance();
    let count = appearance.with_tr(|tr| events_shown(tr, shown, total));
    rsx! { span { class: "caption", "data-testid": "stats-count", "{count}" } }
}

/// The matchups, and the button that shares their card.
#[component]
fn MatchupsView(matchups: Vec<Matchup>, request: Option<StatsCardRequest>) -> Element {
    rsx! {
        MatchupList { matchups }
        div { class: "centered",
            ShareCard { kind: StatsCardKind::Matchups, request }
        }
    }
}

/// A button that draws one stats card and hands it over; with no card (no games yet) it is off. A tap while a card
/// is being drawn or handed over does nothing.
#[component]
fn ShareCard(kind: StatsCardKind, request: Option<StatsCardRequest>) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let busy = InFlight::new(use_signal(|| false));
    // taken in the button's scope: the task below outlives a tap, and reports through what was taken here
    let reporter = Reporter::here();
    let (label, testid, class) = match kind {
        StatsCardKind::Summary => (appearance.tr("Share summary"), "share-summary", "filled-button wide"),
        StatsCardKind::Matchups => (appearance.tr("Share matchups"), "share-matchups", "text-button"),
    };
    let disabled = request.is_none();
    let share = move |_| {
        let Some(claim) = busy.claim() else {
            return;
        };
        let Some(request) = request.clone() else {
            return;
        };
        let services = services.clone();
        // spawn_forever, not spawn: the card is drawn and handed over even when the Stats tab is left meanwhile
        spawn_forever(async move {
            let _claim = claim;
            let name = match request.kind {
                StatsCardKind::Summary => "timtapper-summary.png",
                StatsCardKind::Matchups => "timtapper-matchups.png",
            };
            let made = services.cards.stats_card(request).await.map_err(|why| {
                tracing::error!(%why, "stats card not drawn");
                // the reason is English and was logged above: the person is told the file wasn't made, in their language
                reporter.translate("Could not create the file.")
            });
            hand_over(reporter, name, "image/png", made).await;
        });
    };
    rsx! {
        button { class, disabled, "data-testid": testid, onclick: share,
            IconView { icon: icons::SHARE, size: 18.0 }
            {label}
        }
    }
}

/// The Stats filters' change: remembered for the Stats tab (a failure is told once), then shown.
fn use_stats_apply(mut filters: Signal<Filters>) -> Callback<Filters> {
    let services = use_services();
    // taken in the screen's scope, so the callback can tell a failure without looking for the shell's contexts
    let reporter = Reporter::here();
    use_callback(move |next: Filters| {
        tracing::info!(filters = %next.for_log(), "stats filtered");
        if let Err(why) = remember_filters(services.settings.as_ref(), FilterScope::Stats, &next) {
            reporter.setting_not_saved("stats filters", &why);
        }
        filters.set(next);
    })
}
