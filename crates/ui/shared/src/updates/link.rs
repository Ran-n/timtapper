/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 11:36:50.357185
+ Revised: 	2026/12/27 14:04:12.068464
*/

//! "Check for updates now" on the screens before the workspace, for a copy that can't open its data: Settings can't be
//! reached there, and an update may be what opens it.

use dioxus::prelude::*;
use timtapper_i18n::Lang;

use super::{UpdateStatus, UpdateTask, status_line, use_updates};

/// The link and what the check found under it, in `lang`. A copy that doesn't update itself has none, and so does one
/// busy with an update: the banner says how it goes.
#[component]
pub fn UpdateLink(lang: Lang) -> Element {
    let Some(updates) = use_updates() else {
        return rsx! {};
    };
    let state = (updates.state)();
    let updates_itself = !matches!(state.status, UpdateStatus::SourceBuild | UpdateStatus::GooglePlay);
    if !updates_itself || state.task != UpdateTask::Idle {
        return rsx! {};
    }
    // an offer and a failure are the banner's to say
    let line = matches!(
        state.status,
        UpdateStatus::Checking | UpdateStatus::UpToDate { .. } | UpdateStatus::NoBuild { .. }
    )
    .then(|| status_line(&state.status, &|s: &str| lang.translate(s)));
    let actions = updates.actions.clone();
    rsx! {
        // a version skipped before is offered again: there is no other way to it from here
        button { class: "text-button", "data-testid": "update-check-start", onclick: move |_| actions.stop_skipping(),
            {lang.translate("Check for updates now")}
        }
        if let Some(line) = line {
            p { class: "text muted", role: "status", "data-testid": "update-status-start", "{line}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::prelude::*;
    use timtapper_i18n::Lang;

    use super::{UpdateLink, UpdateStatus, UpdateTask};
    use crate::test_support::render_with;
    use crate::{Schedule, UpdateActions, UpdateState, Updates};

    /// Actions that do nothing: the link only draws.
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
    fn Shown(status: UpdateStatus, task: UpdateTask) -> Element {
        use_context_provider(|| Updates {
            state: Signal::new(UpdateState {
                version: "2.0.0".into(),
                status,
                task,
                automatic: false,
                hidden: None,
                newer_data: true,
                error: None,
            }),
            actions: Rc::new(Quiet),
        });
        rsx! { UpdateLink { lang: Lang::Gl } }
    }

    fn shown(status: UpdateStatus, task: UpdateTask) -> String {
        render_with(
            |(status, task): (UpdateStatus, UpdateTask)| rsx! { Shown { status, task } },
            (status, task),
        )
    }

    #[test]
    fn it_offers_the_check_in_the_persons_language_and_says_what_it_found() {
        let html = shown(UpdateStatus::NotChecked, UpdateTask::Idle);
        assert!(html.contains("Buscar actualizacións agora"), "{html}");
        assert!(!html.contains("update-status-start"), "nothing checked yet: {html}");
        let html = shown(UpdateStatus::UpToDate { at: "14:02".into() }, UpdateTask::Idle);
        assert!(html.contains("update-status-start") && html.contains("14:02"), "{html}");
    }

    #[test]
    fn a_failure_is_left_to_the_banner() {
        let html = shown(UpdateStatus::Failed { reasons: Vec::new() }, UpdateTask::Idle);
        assert!(html.contains("update-check-start"), "{html}");
        assert!(!html.contains("update-status-start"), "{html}");
    }

    #[test]
    fn a_copy_that_is_updated_elsewhere_or_is_updating_has_none() {
        let version = || "2.0.1".to_owned();
        for (status, task) in [
            (UpdateStatus::SourceBuild, UpdateTask::Idle),
            (UpdateStatus::GooglePlay, UpdateTask::Idle),
            (UpdateStatus::Checking, UpdateTask::Installing { version: version() }),
        ] {
            assert!(!shown(status, task).contains("<button"));
        }
    }
}
