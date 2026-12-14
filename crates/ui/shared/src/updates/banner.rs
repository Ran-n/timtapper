/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.390177
+ Revised: 	2026/12/14 20:36:30.175416
*/

//! The update banner, in every screen's top area (the tabs' shell and the event page, where it stays on top as the
//! screen scrolls) and on the start and database-failure screens, so a copy that can't open newer data can still
//! update: the offer with "Update and restart", "Skip this version" and ×; the download's
//! progress with Cancel; the installed update waiting for a restart; a failure.

use dioxus::prelude::*;
use timtapper_i18n::{Lang, fill};

use super::{UpdateState, UpdateStatus, UpdateTask, error_sentence, progress_text, use_updates};
use crate::{Appearance, IconView, icons};

/// The banner, when there is something to say; in the app's language, or `fallback`'s before the workspace runs
/// (the start screen).
#[component]
pub fn UpdateBanner(#[props(default = Lang::En)] fallback: Lang) -> Element {
    let Some(updates) = use_updates() else {
        return rsx! {};
    };
    let appearance = try_use_context::<Appearance>();
    let tr = move |s: &str| appearance.map_or_else(|| fallback.translate(s), |a| a.tr(s));
    let state = (updates.state)();
    let Some(message) = message(&state, tr) else {
        return rsx! {};
    };
    let actions = updates.actions.clone();
    rsx! {
        div { class: "update-banner", role: "status", "data-testid": "update-banner",
            p { class: "text", "{message}" }
            div { class: "buttons",
                match &state.task {
                    UpdateTask::Downloading { .. } => rsx! {
                        button { class: "text-button", "data-testid": "update-cancel",
                            onclick: { let a = actions.clone(); move |_| a.cancel() }, {tr("Cancel")} }
                    },
                    UpdateTask::Installed { .. } => rsx! {
                        button { class: "filled-button", "data-testid": "update-restart",
                            onclick: { let a = actions.clone(); move |_| a.restart_now() }, {tr("Restart now")} }
                    },
                    // Android's installer says nothing back: if the person cancelled it, this starts it again
                    UpdateTask::HandedOver { .. } => rsx! {
                        button { class: "text-button", "data-testid": "update-retry",
                            onclick: { let a = actions.clone(); move |_| a.install() }, {tr("Try again")} }
                    },
                    UpdateTask::Idle if matches!(state.status, UpdateStatus::Available { .. }) => rsx! {
                        button { class: "filled-button", "data-testid": "update-install",
                            onclick: { let a = actions.clone(); move |_| a.install() }, {tr("Update and restart")} }
                        button { class: "text-button", "data-testid": "update-skip",
                            onclick: { let a = actions.clone(); move |_| a.skip() }, {tr("Skip this version")} }
                    },
                    UpdateTask::Idle => rsx! {},
                }
                button { class: "icon-button", "aria-label": tr("Hide"), "data-testid": "update-hide",
                    onclick: { let a = actions.clone(); move |_| a.hide_banner() },
                    IconView { icon: icons::CLOSE, size: 20.0 }
                }
            }
        }
    }
}

/// What the banner says, or `None` when it has nothing to show (or was hidden for this version).
fn message(state: &UpdateState, tr: impl Fn(&str) -> String + Copy) -> Option<String> {
    match &state.task {
        UpdateTask::Downloading { version, done, total } => Some(fill(
            &tr("Downloading Timtapper {version}… {progress}"),
            &[("version", version), ("progress", &progress_text(*done, *total))],
        )),
        UpdateTask::Installed { version } => Some(fill(
            &tr("Timtapper {version} is installed. It starts when you close Timtapper."),
            &[("version", version)],
        )),
        UpdateTask::HandedOver { version } => Some(fill(
            &tr("Timtapper {version} was handed to Android's installer."),
            &[("version", version)],
        )),
        UpdateTask::Idle => {
            if let Some(error) = &state.error {
                return Some(error_sentence(error, &tr));
            }
            match &state.status {
                UpdateStatus::Available { version, .. } if state.hidden.as_ref() != Some(version) => {
                    Some(fill(&tr("Timtapper {version} is available."), &[("version", version)]))
                }
                _ => None,
            }
        }
    }
}
