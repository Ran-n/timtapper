/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:30:00.000000
+ Revised: 	2026/12/25 00:04:31.101106
*/

//! The entry panel (item 56), inline on an Upcoming row: **Enter** opens TCG+'s questions under the row, and **Enter
//! this event** sends the answers once and shows TCG+'s answer in words. A form the panel can't answer in full, or a
//! refusal the app can't make sense of, opens the event's TCG+ page instead. Nothing here is a dialog, and nothing is
//! sent twice: a failed write is shown, not repeated, and one that may have gone through re-reads the list. The withdrawal is in `withdraw_panel`.

use std::{collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;
use timtapper_i18n::to_translate;
use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, FormKind, FormQuestion, ImportReason, event_page};
use timtapper_ui_shared::use_appearance;

use crate::port::{TcgPlusPort, port};

/// The questions as they are being answered: the chosen values per question id.
type Picked = BTreeMap<i64, Vec<String>>;

/// What the panel shows of the questions: being read, read, or refused.
#[derive(Clone, PartialEq)]
enum Form {
    /// Being read from TCG+.
    Loading,
    /// Read.
    Ready(EntryForm),
    /// Refused: the reason in words.
    Failed(ImportReason),
}

/// Said under a write whose answer didn't come: it isn't known whether TCG+ took it, and the list is read again.
pub(crate) const UNCLEAR: &str = to_translate("Check the list before you try again: TCG+ may have taken it.");

/// TCG+'s answer to an entry, or why it couldn't be sent.
type Outcome = Option<Result<EntryAnswer, ImportReason>>;

/// The entry panel under an Upcoming row: its questions, the send, and TCG+'s answer. `again`: the row, read since, is
/// still open, so an entry that failed can be sent again.
#[component]
pub fn EntryPanel(tcg_id: i64, title: String, reload: Signal<u64>, again: bool) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let form = use_signal(|| Form::Loading);
    let picked: Signal<Picked> = use_signal(BTreeMap::new);
    let outcome: Signal<Outcome> = use_signal(|| None);
    use_questions(Rc::clone(&port), tcg_id, form);
    let body = match form() {
        Form::Loading => rsx! { p { class: "text", role: "status", {appearance.tr("Loading the questions…")} } },
        Form::Failed(reason) => {
            let why = appearance.with_tr(|tr| reason.call_label(tr));
            rsx! { p { class: "text error", role: "alert", "{why}" } }
        }
        Form::Ready(read) => rsx! {
            Questions { tcg_id, form: read, picked, outcome, reload, again }
        },
    };
    rsx! {
        div { class: "tcg-entry-panel", "data-testid": "tcg-plus-entry-panel", aria_label: "{title}", {body} }
    }
}

/// Reads the event's questions once, when the panel opens.
fn use_questions(port: Rc<dyn TcgPlusPort>, tcg_id: i64, mut form: Signal<Form>) {
    use_effect(move || {
        let port = Rc::clone(&port);
        spawn(async move {
            form.set(match port.questionnaire(tcg_id).await {
                Ok(read) => Form::Ready(read),
                Err(reason) => {
                    tracing::warn!(?reason, "TCG+ questions not read");
                    Form::Failed(reason)
                }
            });
        });
    });
}

/// The questions, the send and TCG+'s answer. A form the panel can't answer in full links to the event's page.
#[component]
fn Questions(
    tcg_id: i64,
    form: EntryForm,
    picked: Signal<Picked>,
    outcome: Signal<Outcome>,
    reload: Signal<u64>,
    again: bool,
) -> Element {
    let appearance = use_appearance();
    let page = event_page(tcg_id);
    rsx! {
        if !form.intro.is_empty() {
            p { class: "text tcg-entry-intro", "{form.intro}" }
        }
        for question in form.questions.clone() {
            QuestionField { key: "{question.id}", question, picked }
        }
        if form.unsupported {
            p { class: "text", {appearance.tr("Answer this event's questions on TCG+")} " "
                a { href: "{page}", target: "_blank", rel: "noopener", {appearance.tr("Open the TCG+ page")} }
            }
        }
        EnterButton { tcg_id, form: form.clone(), picked, outcome, reload, again }
        if let Some(result) = outcome() {
            OutcomeLine { result }
        }
    }
}

/// One question: radio buttons, checkboxes, a text area, or a number, as TCG+ asks it.
#[component]
fn QuestionField(question: FormQuestion, picked: Signal<Picked>) -> Element {
    let id = question.id;
    rsx! {
        fieldset { class: "tcg-entry-question", "data-testid": "tcg-plus-entry-question",
            legend { "{question.title}" }
            match question.kind {
                FormKind::Single => rsx! {
                    for option in question.options.clone() {
                        label { class: "tcg-entry-choice",
                            input { r#type: "radio", name: "tcg-q{id}", value: "{option}",
                                onchange: move |_| choose_only(picked, id, option.clone()),
                            }
                            " {option}"
                        }
                    }
                },
                FormKind::Multiple => rsx! {
                    for option in question.options.clone() {
                        label { class: "tcg-entry-choice",
                            input { r#type: "checkbox", value: "{option}",
                                onchange: move |e| {
                                    if e.checked() {
                                        add_choice(picked, id, option.clone());
                                    } else {
                                        remove_choice(picked, id, &option);
                                    }
                                },
                            }
                            " {option}"
                        }
                    }
                },
                FormKind::Text | FormKind::Number => rsx! {
                    textarea { class: "tcg-entry-text", "data-testid": "tcg-plus-entry-text",
                        oninput: move |e| choose_only(picked, id, e.value()),
                    }
                },
            }
        }
    }
}

/// Makes `value` the only answer to question `id` (a radio button, or a text).
fn choose_only(mut picked: Signal<Picked>, id: i64, value: String) {
    picked.with_mut(|all| {
        all.insert(id, vec![value]);
    });
}

/// Adds `value` to question `id`'s chosen values, in the order they were chosen.
fn add_choice(mut picked: Signal<Picked>, id: i64, value: String) {
    picked.with_mut(|all| all.entry(id).or_default().push(value));
}

/// Removes `value` from question `id`'s chosen values.
fn remove_choice(mut picked: Signal<Picked>, id: i64, value: &str) {
    picked.with_mut(|all| {
        if let Some(chosen) = all.get_mut(&id) {
            chosen.retain(|v| v != value);
        }
    });
}

/// When an entry may be sent, by what came of the last one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sending {
    /// Now: none was sent, or TCG+ turned it down (its reason may be put right).
    Now,
    /// Once the row, read again, is still open: it failed, and may have gone through all the same.
    OnceStillOpen,
    /// Not again: the player is in, or on the waiting list.
    Never,
}

fn sending_after(outcome: Outcome) -> Sending {
    match outcome {
        None | Some(Ok(EntryAnswer::Declined(_) | EntryAnswer::NeedsAddress)) => Sending::Now,
        Some(Err(_)) => Sending::OnceStillOpen,
        Some(Ok(EntryAnswer::Entered | EntryAnswer::Waitlisted)) => Sending::Never,
    }
}

/// The primary button: sends the picked answers once, with each question's title as TCG+ sends it back, and keeps
/// TCG+'s answer. A success re-reads the Upcoming tab.
#[component]
fn EnterButton(
    tcg_id: i64,
    form: EntryForm,
    picked: Signal<Picked>,
    outcome: Signal<Outcome>,
    reload: Signal<u64>,
    again: bool,
) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let mut sending = use_signal(|| false);
    let allowed = match sending_after(outcome()) {
        Sending::Now => true,
        Sending::OnceStillOpen => again,
        Sending::Never => false,
    };
    rsx! {
        button { class: "filled-button", "data-testid": "tcg-plus-enter", disabled: sending() || !allowed,
            onclick: move |_| {
                // a second click can come before the button is drawn disabled
                if sending.replace(true) {
                    return;
                }
                let answers = answers_of(&form, &picked.read());
                let port = Rc::clone(&port);
                spawn(async move {
                    let result = port.enter(tcg_id, answers).await;
                    let entered = matches!(result, Ok(EntryAnswer::Entered | EntryAnswer::Waitlisted));
                    if entered || result.is_err_and(ImportReason::may_have_gone_through) {
                        reload.with_mut(|n| *n += 1);
                    }
                    let mut outcome = outcome;
                    outcome.set(Some(result));
                    sending.set(false);
                });
            },
            {appearance.tr("Enter this event")}
        }
    }
}

/// The answers for the questions that have a value, in the form's order, with the titles TCG+ sends back.
fn answers_of(form: &EntryForm, picked: &Picked) -> Vec<FormAnswer> {
    form.questions
        .iter()
        .filter_map(|question| {
            let values = picked.get(&question.id).filter(|values| !values.is_empty())?;
            Some(FormAnswer {
                question: question.id,
                title: question.title.clone(),
                values: values.clone(),
            })
        })
        .collect()
}

/// TCG+'s answer in words, or the reason it couldn't be sent.
#[component]
fn OutcomeLine(result: Result<EntryAnswer, ImportReason>) -> Element {
    let appearance = use_appearance();
    match result {
        Ok(answer) => {
            let line = appearance.with_tr(|tr| answer.label(tr));
            rsx! { p { class: "text", role: "status", "data-testid": "tcg-plus-entry-result", "{line}" } }
        }
        Err(reason) => {
            let why = appearance.with_tr(|tr| reason.call_label(tr));
            rsx! {
                p { class: "text error", role: "alert", "data-testid": "tcg-plus-entry-result", "{why}" }
                if reason.may_have_gone_through() {
                    p { class: "text", "data-testid": "tcg-plus-unclear", {appearance.tr(UNCLEAR)} }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Picked, Sending, answers_of, sending_after};
    use timtapper_tcg_import::{EntryAnswer, EntryForm, EntryReason, FormKind, FormQuestion, ImportReason};

    fn question(id: i64, title: &str) -> FormQuestion {
        FormQuestion {
            id,
            kind: FormKind::Text,
            title: title.into(),
            options: Vec::new(),
            required: false,
        }
    }

    #[test]
    fn an_entry_is_sent_again_only_when_it_is_known_not_to_have_gone_through() {
        assert_eq!(sending_after(None), Sending::Now);
        let unanswered = EntryAnswer::Declined(EntryReason::AnswersMissing);
        assert_eq!(sending_after(Some(Ok(unanswered))), Sending::Now);
        assert_eq!(sending_after(Some(Ok(EntryAnswer::Entered))), Sending::Never);
        assert_eq!(sending_after(Some(Ok(EntryAnswer::Waitlisted))), Sending::Never);
        assert_eq!(sending_after(Some(Err(ImportReason::Network))), Sending::OnceStillOpen);
    }

    #[test]
    fn only_the_answered_questions_are_sent_with_their_titles_in_the_form_order() {
        let form = EntryForm {
            intro: String::new(),
            questions: vec![
                question(12, "Played before?"),
                question(4, "Heard of us?"),
                question(9, "Anything?"),
            ],
            unsupported: false,
        };
        let mut picked = Picked::new();
        picked.insert(4, vec!["Friend".into(), "Web".into()]);
        picked.insert(12, Vec::new());
        let answers = answers_of(&form, &picked);
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0].question, 4);
        assert_eq!(answers[0].title, "Heard of us?");
        assert_eq!(answers[0].values, ["Friend", "Web"]);
    }
}
