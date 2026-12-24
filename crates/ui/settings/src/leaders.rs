/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.426142
+ Revised: 	2026/12/25 00:04:29.059638
*/

//! Settings' Leaders section (the Python app's (1.5.0) `ui/settings_view.py`): how many leaders the catalogue has, and
//! "Update leaders", which downloads the catalogue now and says what changed.

use std::rc::Rc;

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_catalog::LeaderStore;
use timtapper_i18n::{Translate, fill};
use timtapper_ui_shared::{
    Appearance, FailureOnce, IconView, InFlight, LeaderUpdateError, LeadersUpdated, NoticeKind, NoticeOnce, Notifier,
    Section, icons, notice_due, read_error_sentence, store_error_sentence, use_appearance, use_notifier, use_services,
};

/// Whether a leader update is running. It is app-wide, not the screen's: the download outlives the screen that
/// started it, so leaving Settings and coming back shows it still running.
static UPDATING: GlobalSignal<bool> = GlobalSignal::new(|| false);

/// The catalogue's size and the on-demand update.
#[component]
pub fn Leaders() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let failures: Rc<FailureOnce> = use_hook(Rc::default);
    // the stand-in is no card: it isn't counted
    let count = services.read(|store| store.leaders().map(|l| l.iter().filter(|l| !l.is_stand_in()).count()));
    if let Some(error) = failures.record(&count) {
        tracing::error!(%error, "leader count unreadable");
    }
    let count_line = match count {
        Ok(n) => {
            let text = fill(
                &appearance.tr("{n} leaders in the catalogue. New sets are added automatically."),
                &[("n", &n.to_string())],
            );
            rsx! { p { class: "text", "{text}" } }
        }
        Err(e) => {
            let sentence = appearance.with_tr(|t| read_error_sentence(&e, t));
            rsx! { p { class: "text error", role: "alert", "data-testid": "leaders-unreadable", "{sentence}" } }
        }
    };
    rsx! {
        Section { title: appearance.tr("Leaders") }
        {count_line}
        UpdateButton {}
    }
}

/// "Update leaders": one update at a time, and it keeps running when Settings is left.
#[component]
fn UpdateButton() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let flag = InFlight::new(UPDATING.signal());
    let busy = *UPDATING.read();
    let tr = |s: &str| appearance.tr(s);
    let update = move |_| {
        let Some(claim) = flag.claim() else {
            return;
        };
        let services = services.clone();
        let notice = services.stale_notice.clone();
        // spawn_forever, not spawn: a task spawned here is dropped when Settings is left, which would cancel the
        // download and skip the change it makes
        spawn_forever(async move {
            let _claim = claim;
            let outcome = services.leader_updates.run(services.store.clone()).await;
            // the update saved (or failed to save) what it changed itself, so the screens only redraw; a refused keep
            // still changed the catalogue in memory, so they redraw then too
            services.refresh();
            if let Err(LeaderUpdateError::Store(error)) = &outcome {
                services.met(error);
            }
            report(&outcome, appearance, notifier, &notice);
        });
    };
    rsx! {
        div { class: "buttons",
            // busy is `aria-disabled` and dimmed, not `disabled`: a disabled button drops the focus the person pressed it
            // with; a press while busy does nothing (`flag.claim` refuses a second update)
            button { class: if busy { "tonal-button at-limit" } else { "tonal-button" }, "aria-disabled": "{busy}",
                "aria-busy": "{busy}", "data-testid": "update-leaders", onclick: update,
                IconView { icon: icons::CLOUD_DOWNLOAD, size: 18.0 }
                if busy { {tr("Updating…")} } else { {tr("Update leaders")} }
            }
            if busy {
                span { class: "spinner", role: "progressbar", "aria-label": tr("Updating leaders") }
            }
        }
    }
}

/// Tells the person what the update did. A store refusal is logged every time, but its notice is left out when the
/// stale notice rule (`notice_due`) says it was told already or the stale banner says it.
fn report(
    outcome: &Result<LeadersUpdated, LeaderUpdateError>,
    appearance: Appearance,
    notifier: Notifier,
    stale_notice: &NoticeOnce,
) {
    match outcome {
        Err(LeaderUpdateError::Network(why) | LeaderUpdateError::Other(why)) => {
            tracing::warn!(%why, "leader update failed");
        }
        Err(LeaderUpdateError::Store(error)) => {
            tracing::error!(error = %error, "leader update not kept");
            if !notice_due(stale_notice, error) {
                return;
            }
        }
        Ok(_) => {}
    }
    let (text, kind) = appearance.with_tr(|tr| update_notice(outcome, tr));
    match kind {
        NoticeKind::Info => notifier.info(text),
        NoticeKind::Error => notifier.error(text),
    }
}

/// What the update did, as the Python app's (1.5.0) `ui/settings_view.py` words it: a count, with the pictures that
/// failed as an error.
fn update_notice(outcome: &Result<LeadersUpdated, LeaderUpdateError>, tr: Translate<'_>) -> (String, NoticeKind) {
    match outcome {
        Ok(done) => {
            let mut text = fill(
                &tr("Leaders updated: {added} new, {updated} changed"),
                &[
                    ("added", &done.added.to_string()),
                    ("updated", &done.updated.to_string()),
                ],
            );
            if done.failed_portraits == 0 {
                return (text, NoticeKind::Info);
            }
            text.push_str(" · ");
            text.push_str(&match done.failed_portraits {
                1 => tr("1 picture could not be downloaded"),
                n => fill(&tr("{n} pictures could not be downloaded"), &[("n", &n.to_string())]),
            });
            (text, NoticeKind::Error)
        }
        Err(LeaderUpdateError::Network(_)) => (
            tr("Could not download leaders — check your connection and try again"),
            NoticeKind::Error,
        ),
        Err(LeaderUpdateError::Store(error)) => (store_error_sentence(error, tr), NoticeKind::Error),
        Err(LeaderUpdateError::Other(_)) => (tr("Could not update leaders."), NoticeKind::Error),
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod unreadable_tests;
