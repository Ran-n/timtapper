/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:12:00.000000
+ Revised: 	2026/12/23 07:12:00.000000
*/

//! The owner's entry work (item 56): the questions before an entry, the entry, and the withdrawal. Each write is sent
//! once through the importer and never repeated here; a refusal by TCG+ is an answer in words, and any other failure
//! goes to the screen as its reason. The entered list is read again by the screen (the Upcoming tab reloads).

use timtapper_tcg_import::{EntryAnswer, EntryForm, FormAnswer, WithdrawAnswer};
use timtapper_tcg_importer::ImportError;
use timtapper_tcg_plus::TcgPlusError;

use super::entry_map::{answer_of, form_of, outcome_of, refusal_of};
use super::owner::{Owner, Reply, answer};

impl Owner {
    /// Serves the questions of an event.
    pub(super) async fn answer_questionnaire(&mut self, event: i64, reply: Reply<EntryForm>) {
        let result = self.questionnaire(event).await;
        answer(reply, self.settle(result));
    }

    /// Serves an entry with the player's answers.
    pub(super) async fn answer_enter(&mut self, event: i64, answers: Vec<FormAnswer>, reply: Reply<EntryAnswer>) {
        let result = self.enter(event, &answers).await;
        answer(reply, self.settle(result));
    }

    /// Serves a withdrawal.
    pub(super) async fn answer_withdraw(&mut self, event: i64, reply: Reply<WithdrawAnswer>) {
        let result = self.withdraw(event).await;
        answer(reply, self.settle(result));
    }

    async fn questionnaire(&mut self, event: i64) -> Result<EntryForm, ImportError> {
        let questionnaire = self.importer()?.questionnaire(event).await?;
        Ok(form_of(questionnaire))
    }

    async fn enter(&mut self, event: i64, answers: &[FormAnswer]) -> Result<EntryAnswer, ImportError> {
        let sent: Vec<_> = answers.iter().map(answer_of).collect();
        match self.importer()?.enter(event, &sent).await {
            Ok(entry) => {
                tracing::info!(event, ?entry, "TCG+ entry answered");
                Ok(outcome_of(entry))
            }
            Err(ImportError::Tcg(TcgPlusError::Declined(declined))) => {
                tracing::info!(event, status = declined.status, "TCG+ turned the entry down");
                Ok(EntryAnswer::Declined(refusal_of(&declined)))
            }
            Err(error) => Err(error),
        }
    }

    async fn withdraw(&mut self, event: i64) -> Result<WithdrawAnswer, ImportError> {
        match self.importer()?.withdraw(event).await {
            Ok(()) => {
                tracing::info!(event, "TCG+ entry withdrawn");
                Ok(WithdrawAnswer::Withdrawn)
            }
            Err(ImportError::Tcg(TcgPlusError::Declined(declined))) if declined.no_route() => {
                tracing::info!(event, "TCG+ has no withdrawal route here: done on its page");
                Ok(WithdrawAnswer::OnSite)
            }
            Err(error) => Err(error),
        }
    }
}
