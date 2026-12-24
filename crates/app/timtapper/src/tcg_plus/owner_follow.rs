/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:37:40.875088
+ Revised: 	2026/12/25 00:04:26.597674
*/

//! The owner's answer to the live follower's entered-events read (item 52): the entered events that start today, as the
//! rows the From TCG+ list shows (each marked with its stored id when it is stored).

use std::collections::BTreeMap;

use timtapper_storage::SharedStore;
use timtapper_tcg_importer::{ImportError, Shared, finish_listing};
use timtapper_ui_tcg_plus::TcgRow;

use super::owner::{Command, Owner, answer};
use super::rows;

impl Owner {
    /// The commands of the merge answers and the entered read: each answered at once, the same as the rest.
    pub(super) async fn handle_more(&mut self, command: Command) {
        match command {
            Command::Link(tcg_id, event_id, reply) => {
                let result = self.link_into(tcg_id, event_id).await;
                answer(reply, self.settle_kept(result));
            }
            Command::KeepBoth(tcg_id, reply) => {
                let result = self.keep_both(tcg_id).await;
                answer(reply, self.settle_kept(result));
            }
            Command::UndoLink(reply) => {
                let result = self.undo_link().await;
                answer(reply, self.settle_kept(result));
            }
            Command::Entered(reply) => {
                let result = self.entered_today().await;
                answer(reply, self.settle(result));
            }
            Command::Questionnaire(event, reply) => self.answer_questionnaire(event, reply).await,
            Command::Enter(event, answers, reply) => self.answer_enter(event, answers, reply).await,
            Command::Withdraw(event, reply) => self.answer_withdraw(event, reply).await,
            Command::MergeCopy(imported, manual, reply) => {
                let result = self.merge_copy(imported, manual).await;
                answer(reply, self.settle_kept(result));
            }
            _ => tracing::error!("a TCG+ command reached the wrong handler"),
        }
    }

    /// The entered events of today (the first page of TCG+'s entered tab), as rows.
    pub(super) async fn entered_today(&mut self) -> Result<Vec<TcgRow>, ImportError> {
        let events = self.importer()?.entered_first_page().await?;
        let listed = finish_listing(&self.store, events)?;
        let stored = stored_by_tcg_id(&self.store)?;
        let today = timtapper_clock::today_local();
        let checking = self.importer.as_ref().map_or(&[][..], |importer| importer.checking());
        Ok(listed
            .iter()
            .map(|event| rows::row(event, &stored, &today, checking))
            .filter(|row| row.today)
            .collect())
    }
}

/// The stored events' ids by TCG+ id.
fn stored_by_tcg_id(store: &SharedStore) -> Result<BTreeMap<i64, i64>, ImportError> {
    let events = store.with(|s| s.events()).map_err(ImportError::Store)?;
    Ok(events
        .into_iter()
        .filter_map(|event| event.tcg_plus_event_id.map(|tcg| (tcg, event.id)))
        .collect())
}
