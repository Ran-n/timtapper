/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.915053
+ Revised: 	2026/12/05 22:42:23.195848
*/

//! The yes/no question before a destructive action (`ui/widgets.py`'s `confirm`), the one place a modal is
//! warranted. A component asks through [`Confirmer`]; the shell shows the question with [`ConfirmDialog`].

use dioxus::prelude::*;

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
    pub on_yes: Callback<()>,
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

    fn close(mut self) {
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
            question.on_yes.call(());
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
    let on_yes = question.on_yes;
    rsx! {
        div { class: "scrim",
            div { class: "dialog", role: "alertdialog", "aria-modal": "true", "data-testid": "confirm",
                h3 { class: "dialog-title", "{question.title}" }
                p { class: "dialog-body", "{question.body}" }
                div { class: "dialog-actions",
                    button { class: "text-button", "data-testid": "confirm-cancel", onclick: move |_| confirmer.close(), "{question.cancel}" }
                    button {
                        class: "filled-button danger",
                        "data-testid": "confirm-yes",
                        onclick: move |_| {
                            confirmer.close();
                            on_yes.call(());
                        },
                        "{question.confirm}"
                    }
                }
            }
        }
    }
}
