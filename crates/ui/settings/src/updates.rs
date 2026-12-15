/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:44:24.294859
+ Revised: 	2026/12/15 15:49:47.368394
*/

//! Settings › Updates: the running version, the last check's line, the daily check (remembered), "Check now",
//! "Stop skipping X", and the same install control as the banner. A build from source shows its version and how to
//! update it, and no controls; the web build (no updater) shows nothing.

use dioxus::prelude::*;
use timtapper_i18n::fill;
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
    let line = appearance.with_tr(|tr| status_line(&state.status, tr));
    let error = state
        .error
        .as_ref()
        .map(|e| appearance.with_tr(|tr| error_sentence(e, tr)));
    let source_build = state.status == UpdateStatus::SourceBuild;
    rsx! {
        Section { title: tr("Updates") }
        p { class: "text", "data-testid": "update-version", {fill(&tr("Version {version}"), &[("version", &state.version)])} }
        p { class: "text", "data-testid": "update-status", "{line}" }
        if !source_build {
            p { class: "text muted",
                {tr("Timtapper asks GitHub and GitLab once a day whether a new version is out, sending nothing about you, and installs one only after checking its signature.")}
            }
            if let Some(error) = error {
                p { class: "text error", role: "alert", "{error}" }
            }
            UpdateControls { state: state.clone() }
        }
    }
}

/// The daily-check switch and the buttons: "Check now", "Stop skipping", and the task's own control.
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
            input { r#type: "checkbox", checked: state.automatic,
                onchange: {
                    let a = actions.clone();
                    move |e: FormEvent| a.set_automatic(if e.checked() { Schedule::Daily } else { Schedule::Off })
                } }
            span { class: "switch-track" }
            {tr("Check for updates automatically")}
        }
        div { class: "buttons",
            button { class: "tonal-button", "data-testid": "update-check", disabled: busy,
                onclick: { let a = actions.clone(); move |_| a.check_now() }, {tr("Check now")} }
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

/// What the running task offers: cancel a download, try the installer again, or install an offer.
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
        UpdateTask::HandedOver { .. } => rsx! {
            button { class: "text-button", "data-testid": "update-retry-settings",
                onclick: { let a = actions.clone(); move |_| a.install() }, {tr("Try again")} }
        },
        UpdateTask::Idle if matches!(state.status, UpdateStatus::Available { .. }) => rsx! {
            button { class: "filled-button", "data-testid": "update-install-settings",
                onclick: { let a = actions.clone(); move |_| a.install() }, {tr("Update and restart")} }
        },
        _ => rsx! {},
    }
}
