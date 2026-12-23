/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 06:50:00.000000
+ Revised: 	2026/12/23 06:50:00.000000
*/

//! The entry and the withdrawal of an event (item 56), over the client's writes. Each write is sent once: nothing here
//! renews the sign-in and sends again, and nothing retries. A write that fails is reported as it is, and the caller
//! reads the entered list again before it does anything else.

use timtapper_tcg_plus::{Answer, Entry, EventTab, Page, Questionnaire, withdraw_targets};

use crate::{error::ImportError, importer::Importer, queue::Queue, token::TokenVault};

/// How many entered events a withdrawal reads to find the entry's own id (one page: the player's own list).
const ENTERED_PAGE: u32 = 100;

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// The questions TCG+ asks before entering `event` (none when it has no questionnaire).
    ///
    /// # Errors
    /// [`ImportError`] when TCG+ refuses or can't be reached.
    pub async fn questionnaire(&mut self, event: i64) -> Result<Questionnaire, ImportError> {
        self.tcg.questionnaire(event).await.map_err(ImportError::from)
    }

    /// Enters `event` with `answers`: sent once.
    ///
    /// # Errors
    /// [`ImportError`]; a refusal by TCG+ is [`ImportError::Tcg`] with [`timtapper_tcg_plus::TcgPlusError::Declined`].
    pub async fn enter(&mut self, event: i64, answers: &[Answer]) -> Result<Entry, ImportError> {
        self.tcg.enter(event, answers).await.map_err(ImportError::from)
    }

    /// Withdraws the player from `event`: the entered list gives the entry's own id, then the event's id is tried.
    ///
    /// # Errors
    /// [`ImportError`]; a read of the entered list that fails stops the withdrawal before any write is sent.
    pub async fn withdraw(&mut self, event: i64) -> Result<(), ImportError> {
        let entered = self
            .tcg
            .my_events(
                EventTab::Entered,
                Page {
                    limit: ENTERED_PAGE,
                    offset: 0,
                },
            )
            .await?;
        let targets = withdraw_targets(event, &entered.events);
        self.tcg.withdraw(&targets).await.map_err(ImportError::from)
    }
}
