/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.915053
+ Revised: 	2026/12/15 15:46:09.189909
*/

//! The yes/no question before a destructive action (the Python app's (1.5.0) `ui/widgets.py`'s `confirm`): the one
//! modal question the app asks, shown over a dimmed screen. A component asks through [`Confirmer`]; the shell shows the
//! question with [`ConfirmDialog`]. The leader sheet picks rather than asks, and the event's ⋮ menu is a menu: both are
//! overlays of their own (`leader_picker`, `ui/event`), and they follow the same keyboard rules as this one (`overlay.rs`).

use dioxus::prelude::*;

use crate::overlay::{Action, focus_into, handle_key, restore_focus};

/// The dialog's element id: its focus rules and its labels are named from it.
const DIALOG: &str = "confirm-dialog";

/// A question waiting for an answer.
#[derive(Clone, PartialEq)]
pub struct Question {
    /// The title ("Restore this backup?").
    pub title: String,
    /// What happens on yes.
    pub body: String,
    /// The destructive button's label.
    pub confirm: String,
    /// The way out's label.
    pub cancel: String,
    /// Runs on yes.
    pub on_yes: Action<()>,
}

/// Asks questions. Provided once by the shell; read with [`use_confirmer`].
#[derive(Clone, Copy, PartialEq)]
pub struct Confirmer {
    open: Signal<Option<Question>>,
}

impl Confirmer {
    /// A confirmer with no question open.
    #[must_use]
    pub fn new() -> Self {
        Self {
            open: Signal::new(None),
        }
    }

    /// Asks `question`; its `on_yes` runs only if the person confirms.
    pub fn ask(mut self, question: Question) {
        self.open.set(Some(question));
    }

    /// Whether a question is open.
    #[must_use]
    pub fn is_open(self) -> bool {
        self.open.try_peek().is_ok_and(|open| open.is_some())
    }

    /// Closes the open question without answering it (the screen it was asked on is gone).
    pub fn close(mut self) {
        self.open.set(None);
    }

    /// The open question's title, if one is open (for tests).
    #[cfg(feature = "test-hooks")]
    #[must_use]
    pub fn asking(&self) -> Option<String> {
        self.open.peek().as_ref().map(|q| q.title.clone())
    }

    /// Answers the open question as a tap on its destructive button would (for tests).
    #[cfg(feature = "test-hooks")]
    pub fn answer_yes(self) {
        let question = self.open.peek().clone();
        self.close();
        if let Some(question) = question {
            question.on_yes.run(());
        }
    }

    /// Dismisses the open question as a tap on its way out would (for tests).
    #[cfg(feature = "test-hooks")]
    pub fn answer_no(self) {
        self.close();
    }
}

impl Default for Confirmer {
    fn default() -> Self {
        Self::new()
    }
}

/// The app's [`Confirmer`].
///
/// # Panics
/// Outside the shell, which provides it.
#[must_use]
pub fn use_confirmer() -> Confirmer {
    use_context()
}

/// The open question, if any, over a dimmed screen.
#[component]
pub fn ConfirmDialog() -> Element {
    let confirmer = use_confirmer();
    let Some(question) = (confirmer.open)() else {
        return rsx! {};
    };
    rsx! { ConfirmBody { question } }
}

/// The question on screen, mounted only while it is open: focus moves in on mount and returns when it goes.
#[component]
fn ConfirmBody(question: Question) -> Element {
    let confirmer = use_confirmer();
    use_drop(|| restore_focus(DIALOG));
    let on_yes = question.on_yes;
    rsx! {
        div { class: "scrim",
            div {
                class: "dialog",
                id: DIALOG,
                role: "alertdialog",
                "aria-modal": "true",
                "aria-labelledby": "{DIALOG}-title",
                "aria-describedby": "{DIALOG}-body",
                "data-testid": "confirm",
                // focusable as a whole: a click on the text focuses the dialog, so its keys (Escape, Tab) still reach it
                tabindex: "-1",
                onmounted: move |_| focus_into(DIALOG),
                onkeydown: move |e| handle_key(&e, DIALOG, || confirmer.close()),
                h3 { class: "dialog-title", id: "{DIALOG}-title", "{question.title}" }
                p { class: "dialog-body", id: "{DIALOG}-body", "{question.body}" }
                div { class: "dialog-actions",
                    button { class: "text-button", "data-testid": "confirm-cancel", onclick: move |_| confirmer.close(), "{question.cancel}" }
                    button {
                        class: "filled-button danger",
                        "data-testid": "confirm-yes",
                        onclick: move |_| {
                            confirmer.close();
                            on_yes.run(());
                        },
                        "{question.confirm}"
                    }
                }
            }
        }
    }
}
