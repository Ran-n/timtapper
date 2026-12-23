/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:58:00.000000
+ Revised: 	2026/12/23 15:00:26.169600
*/

//! The merge question on a From TCG+ row (item 48): an import that a hand-made event of its day may be asks, inline under
//! the row, "You already added this event by hand. Merge them?", with each candidate's details and what a merge changes.
//! Merge (per candidate), Keep both and Cancel answer it; after a merge the row offers Undo.

use std::rc::Rc;

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_i18n::{Translate, fill};
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Services, use_appearance, use_services};

use crate::{
    port::{MergeOption, MergeQuestion, PreviewLine, TcgPlusPort, port},
    rows::{RowState, Ui, clear_stored, mark_stored},
};

/// How a row's event came to be stored: merged into a hand-made one, or kept as a new event.
#[derive(Clone, Copy)]
enum How {
    /// Merged into the hand-made event.
    Merged,
    /// Imported as a new event.
    Kept,
}

/// The actions of one question: the port, the row and the screen's shared state.
#[derive(Clone)]
struct Answer {
    /// The port the answers go through.
    port: Rc<dyn TcgPlusPort>,
    /// TCG+'s id of the event being answered.
    tcg_id: i64,
    /// The row's shared state (the rows and their states).
    ui: Ui,
    /// The services, refreshed when the stored events change.
    services: Services,
}

impl Answer {
    /// Shows a refusal on the row in words.
    fn refused(&self, reason: ImportReason) {
        tracing::warn!(?reason, "TCG+ merge not made");
        let mut states = self.ui.states;
        if let Ok(mut states) = states.try_write() {
            states.insert(self.tcg_id, RowState::Failed(reason));
        }
    }

    /// Merges the event into the hand-made one `event_id`; the row then shows Undo.
    pub fn merge(&self, event_id: i64) {
        let me = self.clone();
        self.set_pending();
        spawn_forever(async move {
            match me.port.link(me.tcg_id, event_id).await {
                Ok(id) => me.stored(id, How::Merged),
                Err(reason) => me.refused(reason),
            }
        });
    }

    /// Imports the event as a new one beside the hand-made one ("Keep both").
    pub fn keep_both(&self) {
        let me = self.clone();
        self.set_pending();
        spawn_forever(async move {
            match me.port.keep_both(me.tcg_id).await {
                Ok(id) => me.stored(id, How::Kept),
                Err(reason) => me.refused(reason),
            }
        });
    }

    /// Drops the question: the row is as it was.
    pub fn cancel(&self) {
        let mut states = self.ui.states;
        states.write().remove(&self.tcg_id);
    }

    /// The row waits for the answer.
    fn set_pending(&self) {
        let mut states = self.ui.states;
        states.write().insert(self.tcg_id, RowState::Pending);
    }

    /// Puts the merged events back as they were.
    pub fn undo(&self) {
        let me = self.clone();
        spawn_forever(async move {
            match me.port.undo_link().await {
                Ok(()) => {
                    let mut states = me.ui.states;
                    states.write().remove(&me.tcg_id);
                    clear_stored(me.ui.load, me.tcg_id);
                    me.services.refresh();
                }
                Err(reason) => me.refused(reason),
            }
        });
    }

    /// Shows the stored event on the row and posts a notice naming it.
    fn stored(&self, event_id: i64, how: How) {
        let mut states = self.ui.states;
        if let Ok(mut states) = states.try_write() {
            states.insert(self.tcg_id, RowState::Merged(event_id));
        }
        if let Some(title) = mark_stored(self.ui.load, self.tcg_id, event_id) {
            let text = match how {
                How::Merged => self.ui.appearance.tr("Merged into {title}"),
                How::Kept => self.ui.appearance.tr("Imported: {title}"),
            };
            self.ui.notifier.info(fill(&text, &[("title", &title)]));
        }
        self.services.refresh();
    }
}

/// The question under a row: its candidates, Keep both and Cancel.
#[component]
pub fn MergeAsk(question: MergeQuestion, ui: Ui) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let answer = Answer {
        port,
        tcg_id: question.tcg_id,
        ui,
        services: use_services(),
    };
    let keep = answer.clone();
    let cancel = answer.clone();
    rsx! {
        div { class: "merge-question", "data-testid": "tcg-plus-merge",
            p { {appearance.tr("You already added this event by hand. Merge them?")} }
            for option in question.candidates {
                MergeOptionView { option, tcg_id: question.tcg_id, ui }
            }
            div { class: "buttons",
                button { class: "tonal-button", "data-testid": "tcg-plus-keep-both",
                    onclick: move |_| keep.keep_both(),
                    {appearance.tr("Keep both")}
                }
                button { class: "tonal-button", "data-testid": "tcg-plus-cancel-merge",
                    onclick: move |_| cancel.cancel(),
                    {appearance.tr("Cancel")}
                }
            }
        }
    }
}

/// One candidate: its name, day, leader and rounds, the changes a merge makes, and Merge.
#[component]
fn MergeOptionView(option: MergeOption, tcg_id: i64, ui: Ui) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let rounds = fill(
        &appearance.tr("Rounds: {count}"),
        &[("count", &option.rounds.to_string())],
    );
    let facts = facts_line(&option.date, option.leader.as_deref(), &rounds);
    let event_id = option.event_id;
    let merge = Answer {
        port,
        tcg_id,
        ui,
        services: use_services(),
    };
    rsx! {
        div { class: "merge-option", "data-testid": "tcg-plus-merge-option",
            span { class: "title", "{option.name}" }
            span { class: "facts", "{facts}" }
            for line in option.preview {
                p { class: "preview", {appearance.with_tr(|tr| preview_text(tr, &line))} }
            }
            div { class: "buttons",
                button { class: "filled-button", "data-testid": "tcg-plus-merge-go",
                    onclick: move |_| merge.merge(event_id),
                    {appearance.tr("Merge")}
                }
            }
        }
    }
}

/// What tells a hand-made candidate apart, on one line: its day, its leader's code when it has one, its rounds in words.
pub fn facts_line(date: &str, leader: Option<&str>, rounds: &str) -> String {
    [Some(date), leader.filter(|code| !code.is_empty()), Some(rounds)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// One preview line in words, in the language `tr` translates to.
fn preview_text(tr: Translate<'_>, line: &PreviewLine) -> String {
    match line {
        PreviewLine::Result { round, yours, theirs } => fill(
            &tr("Round {round}: yours says {yours}, TCG+ says {theirs}; TCG+'s result will be used"),
            &[("round", &round.to_string()), ("yours", yours), ("theirs", theirs)],
        ),
        PreviewLine::Added { round } => fill(
            &tr("Round {round} is added from TCG+"),
            &[("round", &round.to_string())],
        ),
    }
}

/// The Undo of a merge on a row: puts the events back as they were.
#[component]
pub fn UndoMerge(tcg_id: i64, ui: Ui) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let answer = Answer {
        port,
        tcg_id,
        ui,
        services: use_services(),
    };
    rsx! {
        button { class: "tonal-button", "data-testid": "tcg-plus-undo-merge", onclick: move |_| answer.undo(),
            {appearance.tr("Undo merge")}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::facts_line;

    #[test]
    fn the_facts_of_a_candidate_are_separated_and_leave_out_a_missing_leader() {
        assert_eq!(
            facts_line("2026-12-23", Some("OP09-061"), "Rounds: 4"),
            "2026-12-23 · OP09-061 · Rounds: 4"
        );
        assert_eq!(facts_line("2026-12-23", None, "Rounds: 0"), "2026-12-23 · Rounds: 0");
        assert_eq!(
            facts_line("2026-12-23", Some(""), "Rounds: 0"),
            "2026-12-23 · Rounds: 0"
        );
    }
}
