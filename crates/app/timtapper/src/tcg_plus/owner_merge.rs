/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:38:44.016670
+ Revised: 	2026/12/25 00:04:27.000619
*/

//! The owner's answers to the merge question (item 48): a TCG+ event linked into a hand-made one, imported as a new event
//! beside it, or the last link undone. The snapshots of the last link are kept in memory for its undo.

use timtapper_tcg_import::LinkChange;
use timtapper_tcg_importer::{ImportAnswer, ImportError, MergeChoice, Shared};
use timtapper_ui_tcg_plus::{ImportAnswer as ScreenAnswer, MergeOption, MergeQuestion, PreviewLine};

use super::owner::Owner;

/// The answer as the screens show it: stored under its id, or the question with its options and previews.
pub(super) fn screen_answer(answer: ImportAnswer) -> ScreenAnswer {
    match answer {
        ImportAnswer::Stored(imported) => ScreenAnswer::Stored(imported.event_id),
        ImportAnswer::Ask(choice) => ScreenAnswer::Ask(question(choice)),
    }
}

/// The question for a choice: each candidate with what a merge into it changes.
fn question(choice: MergeChoice) -> MergeQuestion {
    let candidates = choice
        .candidates
        .into_iter()
        .map(|candidate| MergeOption {
            event_id: candidate.event.id,
            name: candidate.event.name.clone(),
            date: candidate.event.date.clone(),
            leader: candidate.event.leader.as_ref().map(|leader| leader.code.clone()),
            rounds: candidate.event.rounds.len(),
            preview: candidate.changes.iter().map(preview_line).collect(),
        })
        .collect();
    MergeQuestion {
        tcg_id: choice.tcg_plus_id,
        candidates,
    }
}

/// One change as a preview line.
fn preview_line(change: &LinkChange) -> PreviewLine {
    match change {
        LinkChange::Result {
            round_no,
            yours,
            theirs,
        } => PreviewLine::Result {
            round: *round_no,
            yours: yours.letter().to_owned(),
            theirs: theirs.letter().to_owned(),
        },
        LinkChange::Added { round_no } => PreviewLine::Added { round: *round_no },
    }
}

impl Owner {
    /// Links TCG+ event `tcg_id` into the hand-made event `event_id`; keeps the snapshot for an undo. Returns the event's id.
    pub(super) async fn link_into(&mut self, tcg_id: i64, event_id: i64) -> Result<i64, ImportError> {
        let store = self.store.clone();
        let before = self.importer()?.link(&store, tcg_id, event_id).await?;
        let id = before.event.id;
        // the link is stored by now, so what fails after it is not the link's failure
        self.undo = Some(vec![before]);
        if let Err(why) = self.importer()?.check_done(tcg_id) {
            tracing::warn!(?why, "a linked event stays in the check list: the list was not saved");
        }
        Ok(id)
    }

    /// Imports TCG+ event `tcg_id` as a new event. Returns the new event's id.
    pub(super) async fn keep_both(&mut self, tcg_id: i64) -> Result<i64, ImportError> {
        let store = self.store.clone();
        let id = self.importer()?.import_new(&store, tcg_id).await?.event_id;
        self.importer()?.check_done(tcg_id)?;
        Ok(id)
    }

    /// Merges the TCG+ copy `imported_id` into the hand-made event `manual_id` (item 49): the snapshots of both are kept
    /// for an undo. Returns the hand-made event's id.
    pub(super) async fn merge_copy(&mut self, imported_id: i64, manual_id: i64) -> Result<i64, ImportError> {
        let store = self.store.clone();
        let before = vec![
            store.with(|s| s.snapshot(imported_id)).map_err(ImportError::Store)?,
            store.with(|s| s.snapshot(manual_id)).map_err(ImportError::Store)?,
        ];
        store
            .with(|s| s.merge_into_manual(imported_id, manual_id))
            .map_err(ImportError::Store)?;
        store.keep().await.map_err(ImportError::Store)?;
        self.undo = Some(before);
        Ok(manual_id)
    }

    /// Puts back the events of the last link: the hand-made event as it was, and the copy when a merge deleted one.
    pub(super) async fn undo_link(&mut self) -> Result<(), ImportError> {
        let Some(snapshots) = self.undo.take() else {
            return Ok(());
        };
        self.store.with(|s| s.restore(&snapshots)).map_err(ImportError::Store)?;
        self.store.keep().await.map_err(ImportError::Store)?;
        Ok(())
    }
}
