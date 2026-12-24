/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.390177
+ Revised: 	2026/12/25 00:04:30.032488
*/

//! The update banner, in every screen's top area (the tabs' shell and the event page, where it stays on top as the
//! screen scrolls) and on the start and database-failure screens, so a copy that can't open newer data can still
//! update: the offer with "Update and restart", "Skip this version" and ×; the download's
//! progress with Cancel; the installed update restarting (or, if that failed, why and what to do); a failure.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_i18n::{Lang, fill};

use super::{
    UpdateActions, UpdateError, UpdateState, UpdateStatus, UpdateTask, error_sentence, progress_text, use_updates,
};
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
            }
            if hideable(&state) {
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
            &[("version", version), ("progress", &progress_text(*done, *total, &tr))],
        )),
        UpdateTask::Installing { version } => {
            Some(fill(&tr("Installing Timtapper {version}…"), &[("version", version)]))
        }
        UpdateTask::Installed { version } => Some(match &state.error {
            Some(error) => error_sentence(error, &tr),
            None => fill(
                &tr("Timtapper {version} is installed. Restarting…"),
                &[("version", version)],
            ),
        }),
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

/// Whether the banner's × can hide it: only when no task is running. While one is (a download, an installed update
/// restarting into it, a handed-over installer), the banner stays until the task ends, since hiding it would
/// leave the task with no button of its own to act on.
fn hideable(state: &UpdateState) -> bool {
    matches!(state.task, UpdateTask::Idle)
}

/// The buttons for the banner's task: cancel a download, restart, try the installer again, or install and skip the
/// offer, or check again after a check that failed. Each is the way out a state needs. The hide button is drawn by the caller only when [`hideable`] says so.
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
            if !state.newer_data {
                button { class: "text-button", "data-testid": "update-skip",
                    onclick: { let a = actions.clone(); move |_| a.skip() }, {tr("Skip this version")} }
            }
        },
        // the start screen has no other way to check: a copy that can't open newer data tries again from here
        UpdateTask::Idle if matches!(state.error, Some(UpdateError::Check { .. })) => rsx! {
            button { class: "text-button", "data-testid": "update-check-again",
                onclick: { let a = actions.clone(); move |_| a.check_now() }, {tr("Try again")} }
        },
        UpdateTask::Installing { .. } | UpdateTask::Idle => rsx! {},
    }
}

/// The banner's ARIA role: a failure is announced at once (`alert`), while the banner is showing it (idle, as
/// [`message`] shows it); anything else waits its turn (`status`).
fn banner_role(state: &UpdateState) -> &'static str {
    if matches!(state.task, UpdateTask::Idle | UpdateTask::Installed { .. }) && state.error.is_some() {
        "alert"
    } else {
        "status"
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{UpdateBanner, UpdateState, UpdateStatus, UpdateTask, banner_role};
    use crate::test_support::render_with;
    use crate::{Schedule, UpdateActions, UpdateError, Updates};

    /// Actions that do nothing: the banner only draws.
    struct Quiet;

    impl UpdateActions for Quiet {
        fn check_now(&self) {}
        fn install(&self) {}
        fn cancel(&self) {}
        fn skip(&self) {}
        fn stop_skipping(&self) {}
        fn set_automatic(&self, _schedule: Schedule) {}
        fn restart_now(&self) {}
        fn hide_banner(&self) {}
    }

    #[component]
    fn Shown(state: UpdateState) -> Element {
        use_context_provider(|| Updates {
            state: Signal::new(state.clone()),
            actions: Rc::new(Quiet),
        });
        rsx! { UpdateBanner {} }
    }

    fn shown(state: UpdateState) -> String {
        render_with(|s: UpdateState| rsx! { Shown { state: s } }, state)
    }

    fn state(task: UpdateTask, error: Option<UpdateError>) -> UpdateState {
        UpdateState {
            version: "2.0.0".into(),
            status: UpdateStatus::SourceBuild,
            task,
            automatic: false,
            hidden: None,
            newer_data: false,
            error,
        }
    }

    #[test]
    fn an_installed_update_that_will_not_start_says_why_and_what_to_do() {
        let failed = UpdateError::Restart {
            version: "2.3.2".into(),
            reason: "the connection failed".into(),
        };
        let html = shown(state(
            UpdateTask::Installed {
                version: "2.3.2".into(),
            },
            Some(failed),
        ));
        assert!(html.contains("is installed, but it"), "{html}");
        assert!(html.contains("the connection failed"), "{html}");
        assert!(html.contains("Close Timtapper, then start it yourself."), "{html}");
        assert!(html.contains("role=\"alert\""), "{html}");
    }

    #[test]
    fn an_installed_update_never_promises_a_start_on_close() {
        let html = shown(state(
            UpdateTask::Installed {
                version: "2.3.2".into(),
            },
            None,
        ));
        assert!(!html.contains("when you close"), "{html}");
        assert!(html.contains("Restarting"), "{html}");
    }

    #[test]
    fn the_hide_button_is_drawn_only_while_no_task_runs() {
        // an idle failure can be hidden
        let failed = UpdateError::Checksum {
            version: "2.0.1".into(),
        };
        assert!(shown(state(UpdateTask::Idle, Some(failed))).contains("data-testid=\"update-hide\""));
        // a download, an installed update and a handed-over installer have a button of their own, and no hide
        let downloading = UpdateTask::Downloading {
            version: "2.0.1".into(),
            done: 0,
            total: None,
        };
        let html = shown(state(downloading, None));
        assert!(html.contains("data-testid=\"update-cancel\""), "{html}");
        assert!(!html.contains("data-testid=\"update-hide\""), "{html}");
        // going into place: nothing to press
        let installing = UpdateTask::Installing {
            version: "2.0.1".into(),
        };
        let html = shown(state(installing, None));
        assert!(html.contains("Installing Timtapper 2.0.1…"), "{html}");
        assert!(!html.contains("<button"), "{html}");
        let installed = UpdateTask::Installed {
            version: "2.0.1".into(),
        };
        assert!(!shown(state(installed, None)).contains("data-testid=\"update-hide\""));
    }

    #[test]
    fn an_update_that_newer_data_needs_cannot_be_skipped() {
        let offered = |newer_data| {
            shown(UpdateState {
                status: UpdateStatus::Available {
                    version: "2.0.1".into(),
                    at: "10:00".into(),
                },
                newer_data,
                ..state(UpdateTask::Idle, None)
            })
        };
        assert!(offered(false).contains("data-testid=\"update-skip\""));
        let html = offered(true);
        assert!(!html.contains("data-testid=\"update-skip\""), "{html}");
        assert!(html.contains("data-testid=\"update-install\""), "{html}");
    }

    #[test]
    fn a_failed_check_can_be_tried_again_from_the_banner() {
        let failed = UpdateError::Check { reasons: Vec::new() };
        let html = shown(state(UpdateTask::Idle, Some(failed)));
        assert!(html.contains("data-testid=\"update-check-again\""), "{html}");
        assert!(html.contains("role=\"alert\""), "{html}");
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
