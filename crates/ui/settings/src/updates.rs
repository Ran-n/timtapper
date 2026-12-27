/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.294859
+ Revised: 	2026/12/27 14:04:03.029363
*/

//! Settings › Updates: the running version, the last check's line, the automatic check (remembered), "Check now",
//! "Stop skipping X", and the same install control as the banner. A build from source and Google
//! Play's copy show the version and how that copy is updated, and no controls; the web build (no updater) shows nothing.

use dioxus::prelude::*;
use timtapper_i18n::{Translate, fill};
use timtapper_ui_shared::{
    Schedule, Section, UpdateState, UpdateStatus, UpdateTask, error_sentence, progress_text, status_line,
    use_appearance, use_updates,
};

/// The Updates section.
#[component]
pub fn Updates() -> Element {
    let Some(updates) = use_updates() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let state = (updates.state)();
    let line = appearance.with_tr(|tr| shown_line(&state, tr));
    let error = state
        .error
        .as_ref()
        .map(|e| appearance.with_tr(|tr| error_sentence(e, tr)));
    let updates_itself = !matches!(state.status, UpdateStatus::SourceBuild | UpdateStatus::GooglePlay);
    rsx! {
        Section { title: tr("Updates") }
        p { class: "text", "data-testid": "update-version", {fill(&tr("Version {version}"), &[("version", &state.version)])} }
        if let Some(line) = line {
            p { class: "text", "data-testid": "update-status", "{line}" }
        }
        if updates_itself {
            p { class: "text muted",
                {tr("Timtapper asks GitHub and GitLab whether a new version is out each time it opens and every hour while it stays open, sending nothing about you, and installs one only after checking its signature.")}
            }
            if let Some(error) = error {
                p { class: "text error", role: "alert", "{error}" }
            }
            UpdateControls { state: state.clone() }
        }
    }
}

/// The line under the version: the last check's, but not "is available" once that update is installed. Then it says the
/// app is restarting, or nothing when the restart failed (the error below says the update is installed).
fn shown_line(state: &UpdateState, tr: Translate<'_>) -> Option<String> {
    match &state.task {
        UpdateTask::Installed { .. } if state.error.is_some() => None,
        UpdateTask::Installed { version } => Some(fill(
            &tr("Timtapper {version} is installed. Restarting…"),
            &[("version", version)],
        )),
        _ => Some(status_line(&state.status, tr)),
    }
}

/// The automatic-check switch and the buttons: "Check now", "Stop skipping", and the task's own control.
#[component]
fn UpdateControls(state: UpdateState) -> Element {
    let Some(updates) = use_updates() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let actions = updates.actions.clone();
    let busy = matches!(state.status, UpdateStatus::Checking) || state.task != UpdateTask::Idle;
    rsx! {
        label { class: "switch switch-row", "data-testid": "update-automatic",
            input { r#type: "checkbox", role: "switch", checked: state.automatic,
                onchange: {
                    let a = actions.clone();
                    move |e: FormEvent| a.set_automatic(if e.checked() { Schedule::Automatic } else { Schedule::Off })
                } }
            span { class: "switch-track" }
            {tr("Check for updates automatically")}
        }
        div { class: "buttons",
            // busy is `aria-disabled` and dimmed, not `disabled` (a disabled button drops the focus); a press while busy
            // does nothing
            button { class: if busy { "tonal-button at-limit" } else { "tonal-button" }, "data-testid": "update-check",
                "aria-disabled": "{busy}",
                onclick: { let a = actions.clone(); move |_| if !busy { a.check_now() } }, {tr("Check now")} }
            if let UpdateStatus::Skipped { version, .. } = &state.status {
                button { class: "text-button", "data-testid": "update-unskip",
                    onclick: { let a = actions.clone(); move |_| a.stop_skipping() },
                    {fill(&tr("Stop skipping {version}"), &[("version", version)])}
                }
            }
            TaskControl { state: state.clone() }
        }
    }
}

/// What the running task offers: cancel a download, restart into an installed update, try the installer again, or
/// install an offer.
#[component]
fn TaskControl(state: UpdateState) -> Element {
    let Some(updates) = use_updates() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let actions = updates.actions.clone();
    match &state.task {
        UpdateTask::Downloading { done, total, .. } => rsx! {
            span { class: "text", "{progress_text(*done, *total, &tr)}" }
            button { class: "text-button", onclick: { let a = actions.clone(); move |_| a.cancel() }, {tr("Cancel")} }
        },
        UpdateTask::Installed { .. } => rsx! {
            button { class: "filled-button", "data-testid": "update-restart-settings",
                onclick: { let a = actions.clone(); move |_| a.restart_now() }, {tr("Restart now")} }
        },
        UpdateTask::HandedOver { .. } => rsx! {
            button { class: "text-button", "data-testid": "update-retry-settings",
                onclick: { let a = actions.clone(); move |_| a.install() }, {tr("Try again")} }
        },
        UpdateTask::Idle if matches!(state.status, UpdateStatus::Available { .. }) => rsx! {
            button { class: "filled-button", "data-testid": "update-install-settings",
                onclick: { let a = actions.clone(); move |_| a.install() }, {tr("Update and restart")} }
        },
        UpdateTask::Installing { version } => rsx! {
            span { class: "text", {fill(&tr("Installing Timtapper {version}…"), &[("version", version)])} }
        },
        UpdateTask::Idle => rsx! {},
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::prelude::*;
    use timtapper_ui_shared::{
        Schedule, UpdateActions, UpdateError, UpdateState, UpdateStatus, UpdateTask, Updates,
        test_support::{Harness, Setup, render},
    };

    use super::{Updates as UpdatesSection, shown_line};

    /// Updater actions that do nothing: the test only looks at the page.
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

    /// The Updates section under an updater whose automatic check is on.
    #[component]
    fn Section(status: UpdateStatus) -> Element {
        use_context_provider(|| Updates {
            state: Signal::new(UpdateState {
                version: "2.0.0".into(),
                status,
                task: UpdateTask::Idle,
                automatic: true,
                hidden: None,
                newer_data: false,
                error: None,
            }),
            actions: Rc::new(Quiet),
        });
        rsx! { UpdatesSection {} }
    }

    /// The section on a screen of the app.
    fn page() -> Element {
        rsx! { Harness { setup: Setup::new(), Section { status: UpdateStatus::NotChecked } } }
    }

    /// The section while a check runs.
    fn checking_page() -> Element {
        rsx! { Harness { setup: Setup::new(), Section { status: UpdateStatus::Checking } } }
    }

    #[test]
    fn the_automatic_check_is_a_named_switch_that_shows_its_state() {
        let html = render(page);
        assert!(html.contains("data-testid=\"update-automatic\""), "{html}");
        assert!(html.contains("role=\"switch\""), "{html}");
        assert!(html.contains("checked"), "{html}");
    }

    /// The section in the copy Google Play installs.
    fn google_play_page() -> Element {
        rsx! { Harness { setup: Setup::new(), Section { status: UpdateStatus::GooglePlay } } }
    }

    #[test]
    fn google_plays_copy_says_who_updates_it_and_offers_nothing() {
        let html = render(google_play_page);
        assert!(html.contains("Google Play updates this copy of Timtapper."), "{html}");
        for control in ["update-automatic", "update-check", "GitHub"] {
            assert!(!html.contains(control), "{control} in {html}");
        }
    }

    #[test]
    fn a_check_that_is_running_leaves_its_button_focusable_and_dimmed() {
        let html = render(checking_page);
        let tag = button_tag(&html, "update-check");
        assert!(tag.contains("aria-disabled=\"true\""), "{tag}");
        assert!(tag.contains("at-limit"), "{tag}");
        assert!(
            !tag.contains(" disabled"),
            "a disabled button would drop the focus: {tag}"
        );
    }

    #[test]
    fn an_installed_update_is_no_longer_called_available() {
        let mut state = UpdateState {
            version: "2.0.0".into(),
            status: UpdateStatus::Available {
                version: "2.0.1".into(),
                at: "10:00".into(),
            },
            task: UpdateTask::Installed {
                version: "2.0.1".into(),
            },
            automatic: true,
            hidden: None,
            newer_data: false,
            error: None,
        };
        let english = |text: &str| text.to_owned();
        assert_eq!(
            shown_line(&state, &english).as_deref(),
            Some("Timtapper 2.0.1 is installed. Restarting…")
        );
        state.error = Some(UpdateError::Restart {
            version: "2.0.1".into(),
            reason: "it didn't start".into(),
        });
        assert_eq!(shown_line(&state, &english), None, "the error says it");
    }

    /// The opening tag of the button with test id `testid`.
    fn button_tag<'a>(html: &'a str, testid: &str) -> &'a str {
        let at = html
            .find(&format!("data-testid=\"{testid}\""))
            .expect("the button is rendered");
        let start = html[..at].rfind("<button").expect("the button opens a tag");
        let end = html[start..].find('>').map_or(html.len(), |i| start + i);
        &html[start..end]
    }
}
