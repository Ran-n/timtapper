/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.426142
+ Revised: 	2026/12/05 22:26:55.971328
*/

//! Settings' Leaders section (`ui/settings_view.py`): how many leaders the catalogue has, and "Update leaders", which
//! downloads the catalogue now and says what changed.

use dioxus::prelude::*;
use timtapper_catalog::LeaderStore;
use timtapper_i18n::{Translate, fill};
use timtapper_ui_shared::{
    Appearance, IconView, LeaderUpdateError, LeadersUpdated, NoticeKind, Notifier, Section, icons, use_appearance,
    use_notifier, use_services,
};

/// The catalogue's size and the on-demand update.
#[component]
pub fn Leaders() -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let notifier = use_notifier();
    let mut busy = use_signal(|| false);
    let count = services.read(|store| store.leaders().map(|l| l.len()));
    let tr = |s: &str| appearance.tr(s);
    let count_text = match count {
        Ok(n) => fill(
            &tr("{n} leaders in the catalogue. New sets are added automatically."),
            &[("n", &n.to_string())],
        ),
        Err(e) => {
            tracing::error!(error = %e, "leader count unreadable");
            String::new()
        }
    };
    let update = move |_| {
        let services = services.clone();
        busy.set(true);
        spawn(async move {
            let outcome = services.leader_updates.run(services.store.clone()).await;
            if outcome.is_ok() {
                services.changed();
            }
            report(&outcome, appearance, notifier);
            busy.set(false);
        });
    };
    rsx! {
        Section { title: tr("Leaders") }
        p { class: "text", "{count_text}" }
        div { class: "buttons",
            button { class: "tonal-button", disabled: busy(), "data-testid": "update-leaders", onclick: update,
                IconView { icon: icons::CLOUD_DOWNLOAD, size: 18.0 }
                if busy() { {tr("Updating…")} } else { {tr("Update leaders")} }
            }
            if busy() {
                span { class: "spinner", role: "progressbar" }
            }
        }
    }
}

/// Tells the person what the update did.
fn report(outcome: &Result<LeadersUpdated, LeaderUpdateError>, appearance: Appearance, notifier: Notifier) {
    if let Err(LeaderUpdateError::Network(why) | LeaderUpdateError::Other(why)) = outcome {
        tracing::warn!(%why, "leader update failed");
    }
    let (text, kind) = appearance.with_tr(|tr| update_notice(outcome, tr));
    match kind {
        NoticeKind::Info => notifier.info(text),
        NoticeKind::Error => notifier.error(text),
    }
}

/// What the update did, as `ui/settings_view.py` words it: a count, with the pictures that failed as an error.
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
        Err(LeaderUpdateError::Other(why)) => (
            fill(&tr("Could not update leaders ({error})"), &[("error", why)]),
            NoticeKind::Error,
        ),
    }
}

#[cfg(test)]
mod tests {
    use timtapper_ui_shared::{LeaderUpdateError, LeadersUpdated, NoticeKind};

    use super::update_notice;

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
    fn another_failure_names_it_in_every_language() {
        let failed = Err(LeaderUpdateError::Other("bad JSON".into()));
        let (text, _) = update_notice(&failed, &|s: &str| timtapper_i18n::Lang::Gl.translate(s));
        assert!(text.contains("bad JSON") && !text.starts_with("Could not"), "{text}");
    }
}
