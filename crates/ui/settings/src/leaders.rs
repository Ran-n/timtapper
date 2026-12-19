/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.426142
+ Revised: 	2026/12/19 23:22:42.388806
*/

//! Settings' Leaders section (the Python app's (1.5.0) `ui/settings_view.py`): how many leaders the catalogue has, and
//! "Update leaders", which downloads the catalogue now and says what changed.

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_catalog::LeaderStore;
use timtapper_i18n::{Translate, fill};
use timtapper_ui_shared::{
    Appearance, IconView, InFlight, LeaderUpdateError, LeadersUpdated, NoticeKind, Notifier, Reporter, Section, icons,
    read_error_sentence, store_error_sentence, use_appearance, use_notifier, use_services,
};

/// Whether a leader update is running. It is app-wide, not the screen's: the download outlives the screen that
/// started it, so leaving Settings and coming back shows it still running.
static UPDATING: GlobalSignal<bool> = GlobalSignal::new(|| false);

/// The catalogue's size and the on-demand update.
#[component]
pub fn Leaders() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let count = services.read(|store| store.leaders().map(|l| l.len()));
    let count_line = match count {
        Ok(n) => {
            let text = fill(
                &appearance.tr("{n} leaders in the catalogue. New sets are added automatically."),
                &[("n", &n.to_string())],
            );
            rsx! { p { class: "text", "{text}" } }
        }
        Err(e) => {
            tracing::error!(error = %e, "leader count unreadable");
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
    // taken in this screen's scope: the task below outlives the screen, so it reports through what was taken here
    let reporter = Reporter::here();
    let update = move |_| {
        let Some(claim) = flag.claim() else {
            return;
        };
        let services = services.clone();
        // spawn_forever, not spawn: a task spawned here is dropped when Settings is left, which would cancel the
        // download and skip the change it makes
        spawn_forever(async move {
            let _claim = claim;
            let outcome = services.leader_updates.run(services.store.clone()).await;
            if let Err(LeaderUpdateError::Store(error)) = &outcome {
                services.met(error);
            }
            if outcome.is_ok() {
                services.changed_reporting(reporter);
            }
            report(&outcome, appearance, notifier);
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

/// Tells the person what the update did.
fn report(outcome: &Result<LeadersUpdated, LeaderUpdateError>, appearance: Appearance, notifier: Notifier) {
    match outcome {
        Err(LeaderUpdateError::Network(why) | LeaderUpdateError::Other(why)) => {
            tracing::warn!(%why, "leader update failed");
        }
        Err(LeaderUpdateError::Store(_)) | Ok(_) => {}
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
            text.push_str(&fill(
                &tr("{n} pictures could not be downloaded"),
                &[("n", &done.failed_portraits.to_string())],
            ));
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
mod tests {
    use dioxus::prelude::*;
    use timtapper_ui_shared::{
        LeaderUpdateError, LeadersUpdated, NoticeKind,
        test_support::{Harness, Setup, render},
    };

    use super::{UPDATING, UpdateButton, update_notice};

    /// The update button while an update is running.
    #[component]
    fn Busy() -> Element {
        use_hook(|| *UPDATING.write() = true);
        rsx! { UpdateButton {} }
    }

    #[test]
    fn a_running_update_leaves_its_button_focusable_and_dimmed() {
        let html = render(|| rsx! { Harness { setup: Setup::new(), Busy {} } });
        let at = html
            .find("data-testid=\"update-leaders\"")
            .expect("the button is rendered");
        let tag = &html[html[..at].rfind("<button").expect("the button opens a tag")..at];
        assert!(tag.contains("aria-disabled=\"true\""), "{tag}");
        assert!(tag.contains("at-limit"), "{tag}");
        assert!(
            !tag.contains(" disabled"),
            "a disabled button would drop the focus: {tag}"
        );
    }

    fn english(s: &str) -> String {
        s.to_owned()
    }

    #[test]
    fn a_clean_update_counts_what_changed() {
        let done = Ok(LeadersUpdated {
            added: 3,
            updated: 1,
            failed_portraits: 0,
        });
        assert_eq!(
            update_notice(&done, &english),
            ("Leaders updated: 3 new, 1 changed".into(), NoticeKind::Info)
        );
    }

    #[test]
    fn missing_pictures_make_it_an_error_that_counts_them() {
        let done = Ok(LeadersUpdated {
            added: 2,
            updated: 0,
            failed_portraits: 2,
        });
        let (text, kind) = update_notice(&done, &english);
        assert_eq!(
            text,
            "Leaders updated: 2 new, 0 changed · 2 pictures could not be downloaded"
        );
        assert_eq!(kind, NoticeKind::Error);
    }

    #[test]
    fn a_network_failure_asks_to_check_the_connection() {
        let (text, kind) = update_notice(&Err(LeaderUpdateError::Network("timeout".into())), &english);
        assert!(text.starts_with("Could not download leaders"), "{text}");
        assert_eq!(kind, NoticeKind::Error);
    }

    #[test]
    fn another_failure_is_told_in_every_language_without_its_english_reason() {
        let failed = Err(LeaderUpdateError::Other("bad JSON".into()));
        let (text, _) = update_notice(&failed, &|s: &str| timtapper_i18n::Lang::Gl.translate(s));
        assert_eq!(text, "Non se puideron actualizar os líderes.");
        assert!(!text.contains("bad JSON"), "{text}");
    }

    #[test]
    fn a_store_failure_is_told_as_the_store_words_it() {
        let stale = Err(LeaderUpdateError::Store(timtapper_events::StoreError::Stale));
        let (text, kind) = update_notice(&stale, &english);
        assert!(text.starts_with("Your data changed in another tab"), "{text}");
        assert_eq!(kind, NoticeKind::Error);
    }
}
