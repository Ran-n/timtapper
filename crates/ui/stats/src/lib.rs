/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:27.037789
+ Revised: 	2026/12/15 11:21:01.207072
*/

//! The Stats tab (`ui/stats_view.py`): the filters of the Events tab (remembered apart), the summary, the matchups,
//! and the buttons that share the summary and matchups cards with the scope in words. With no games the numbers show
//! dashes and sharing is off.

mod matchups;
mod scope;
mod summary;

use dioxus::prelude::*;
use timtapper_events::EventStore;
use timtapper_i18n::fill;
use timtapper_share_sheet::{Delivery, SharedFile, deliver};
use timtapper_stats::{Filters, matchups, summarize};
use timtapper_ui_shared::{
    FilterDropdowns, FilterScope, IconView, Reporter, Section, StatsCardKind, StatsCardRequest, icons,
    read_error_sentence, remember_filters, remembered_filters, use_appearance, use_leaders, use_notifier, use_services,
};

pub use scope::scope_label;

use crate::{matchups::MatchupList, summary::SummaryTiles};

/// The Stats tab's stylesheet; the shell loads it up front, so the tab never shows unstyled.
pub const STATS_CSS: Asset = asset!("/assets/stats.css");

/// The Stats tab's body.
#[component]
pub fn StatsTab() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let leaders = use_leaders();
    let settings = services.settings.clone();
    let mut filters = use_signal(|| remembered_filters(settings.as_ref(), FilterScope::Stats));
    let tr = |s: &str| appearance.tr(s);
    let events = match services.read(EventStore::events) {
        Ok(events) => events,
        Err(e) => {
            tracing::error!(error = %e, "events unreadable");
            return rsx! { p { class: "text", {appearance.with_tr(|t| read_error_sentence(&e, t))} } };
        }
    };
    let current = filters();
    let summary = summarize(&events, &current);
    let table = matchups(&events, &current);
    let has_games = summary.record.games() > 0;
    let scope = appearance.with_tr(|t| scope_label(&current, &leaders, t));
    // taken in the screen's scope, so the filter callback can tell a failure without looking for the shell's contexts
    let reporter = Reporter::here();
    let apply = {
        let settings = services.settings.clone();
        move |next: Filters| {
            tracing::info!(filters = %next.for_log(), "stats filtered");
            if let Err(why) = remember_filters(settings.as_ref(), FilterScope::Stats, &next) {
                reporter.setting_not_saved("stats filters", &why);
            }
            filters.set(next);
        }
    };
    let share = |kind: StatsCardKind| {
        let request = StatsCardRequest {
            kind,
            events: events.clone(),
            filters: current.clone(),
            scope: scope.clone(),
            lang: (appearance.lang)(),
        };
        let services = services.clone();
        move |_| {
            let (services, request) = (services.clone(), request.clone());
            spawn(async move {
                let name = match request.kind {
                    StatsCardKind::Summary => "timtapper-summary.png",
                    StatsCardKind::Matchups => "timtapper-matchups.png",
                };
                let png = match services.cards.stats_card(request).await {
                    Ok(png) => png,
                    Err(why) => {
                        tracing::error!(%why, "stats card not drawn");
                        notifier.error(fill(
                            &appearance.tr("Could not create the file ({error})"),
                            &[("error", &why)],
                        ));
                        return;
                    }
                };
                match deliver(SharedFile {
                    name,
                    mime: "image/png",
                    bytes: &png,
                })
                .await
                {
                    Ok(Delivery::Saved) => notifier.info(appearance.tr("Saved")),
                    Ok(Delivery::Shared | Delivery::Cancelled) => {}
                    Err(e) => notifier.error(fill(
                        &appearance.tr("Could not share or save the file ({error})"),
                        &[("error", &e.reason)],
                    )),
                }
            });
        }
    };
    let share_summary = share(StatsCardKind::Summary);
    let share_matchups = share(StatsCardKind::Matchups);
    rsx! {
        document::Stylesheet { href: STATS_CSS }
        FilterDropdowns { events: events.clone(), filters: current.clone(), on_change: apply }
        SummaryTiles { summary }
        button { class: "filled-button wide", disabled: !has_games, "data-testid": "share-summary", onclick: share_summary,
            IconView { icon: icons::SHARE, size: 18.0 }
            {tr("Share summary")}
        }
        Section { title: tr("Matchups") }
        MatchupList { matchups: table }
        div { class: "centered",
            button { class: "text-button", disabled: !has_games, "data-testid": "share-matchups", onclick: share_matchups,
                IconView { icon: icons::SHARE, size: 18.0 }
                {tr("Share matchups")}
            }
        }
    }
}
