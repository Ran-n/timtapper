/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.390177
+ Revised: 	2026/12/15 11:25:19.510117
*/

//! The update banner, in every screen's top area (the tabs' shell and the event page, where it stays on top as the
//! screen scrolls) and on the start and database-failure screens, so a copy that can't open newer data can still
//! update: the offer with "Update and restart", "Skip this version" and ×; the download's
//! progress with Cancel; the installed update waiting for a restart; a failure.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_i18n::{Lang, fill};

use super::{UpdateActions, UpdateState, UpdateStatus, UpdateTask, error_sentence, progress_text, use_updates};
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
    let role = banner_role(&state);
    rsx! {
        div { class: "update-banner", role: "{role}", "data-testid": "update-banner",
            p { class: "text", "{message}" }
            div { class: "buttons",
                {task_buttons(&state, &actions, tr)}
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

/// The buttons for the banner's task: cancel a download, restart, try the installer again, or install and skip the
/// offer. Each is the way out a state needs; the hide button is always there, in the caller.
fn task_buttons(state: &UpdateState, actions: &Rc<dyn UpdateActions>, tr: impl Fn(&str) -> String + Copy) -> Element {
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
}

/// The banner's ARIA role: a failure is announced at once (`alert`), while the banner is showing it (idle, as
/// [`message`] shows it); anything else waits its turn (`status`).
fn banner_role(state: &UpdateState) -> &'static str {
    if matches!(state.task, UpdateTask::Idle) && state.error.is_some() {
        "alert"
    } else {
        "status"
    }
}

#[cfg(test)]
mod tests {
    use super::{UpdateState, UpdateStatus, UpdateTask, banner_role};
    use crate::UpdateError;

    fn state(task: UpdateTask, error: Option<UpdateError>) -> UpdateState {
        UpdateState {
            version: "2.0.0".into(),
            status: UpdateStatus::SourceBuild,
            task,
            automatic: false,
            hidden: None,
            error,
        }
    }

    #[test]
    fn a_failed_update_is_an_alert_and_the_rest_are_status() {
        let failed = UpdateError::Checksum {
            version: "2.0.1".into(),
        };
        assert_eq!(banner_role(&state(UpdateTask::Idle, Some(failed.clone()))), "alert");
        assert_eq!(banner_role(&state(UpdateTask::Idle, None)), "status");
        // an old failure does not shout over a download that is running now
        let downloading = UpdateTask::Downloading {
            version: "2.0.1".into(),
            done: 0,
            total: None,
        };
        assert_eq!(banner_role(&state(downloading, Some(failed))), "status");
    }
}
