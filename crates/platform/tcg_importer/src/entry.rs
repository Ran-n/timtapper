/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 06:50:00.000000
+ Revised: 	2026/12/25 00:04:28.227606
*/

//! The entry and the withdrawal of an event (item 56), over the client's writes, and the profile. Each write is sent
//! once: a read renews an expired sign-in once and asks again, a write never does, and nothing retries. A write that fails is reported as it is, and the caller
//! reads the entered list again before it does anything else.

use timtapper_tcg_plus::{Answer, Entry, EventTab, Page, Profile, Questionnaire, TcgPlusError, withdraw_targets};

use crate::{error::ImportError, importer::Importer, queue::Queue, token::TokenVault};

/// How many entered events a withdrawal reads to find the entry's own id (one page: the player's own list).
const ENTERED_PAGE: u32 = 100;

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// The player's profile. A sign-in TCG+ says has expired is renewed once, and the profile asked again.
    ///
    /// # Errors
    /// [`ImportError`] when TCG+ refuses it or the renewal fails.
    pub async fn profile(&mut self) -> Result<Profile, ImportError> {
        match self.tcg.profile().await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                self.tcg.profile().await.map_err(ImportError::from)
            }
            other => other.map_err(ImportError::from),
        }
    }

    /// The questions TCG+ asks before entering `event` (none when it has no questionnaire). A sign-in TCG+ says has
    /// expired is renewed once, and the questions asked again.
    ///
    /// # Errors
    /// [`ImportError`] when TCG+ refuses or can't be reached.
    pub async fn questionnaire(&mut self, event: i64) -> Result<Questionnaire, ImportError> {
        match self.tcg.questionnaire(event).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                self.tcg.questionnaire(event).await.map_err(ImportError::from)
            }
            other => other.map_err(ImportError::from),
        }
    }

    /// Enters `event` with `answers`: sent once. The questions are asked again first, which renews a sign-in that
    /// expired while the player was answering them.
    ///
    /// # Errors
    /// [`ImportError`]; a read that fails stops the entry before it is sent, and a refusal by TCG+ is [`ImportError::Tcg`] with [`timtapper_tcg_plus::TcgPlusError::Declined`].
    pub async fn enter(&mut self, event: i64, answers: &[Answer]) -> Result<Entry, ImportError> {
        self.questionnaire(event).await?;
        self.tcg.enter(event, answers).await.map_err(ImportError::from)
    }

    /// Withdraws the player from `event`: the entered list gives the entry's own id, then the event's id is tried.
    ///
    /// # Errors
    /// [`ImportError`]; a read of the entered list that fails stops the withdrawal before any write is sent.
    pub async fn withdraw(&mut self, event: i64) -> Result<(), ImportError> {
        let page = Page {
            limit: ENTERED_PAGE,
            offset: 0,
        };
        let entered = match self.tcg.my_events(EventTab::Entered, page).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                self.tcg.my_events(EventTab::Entered, page).await?
            }
            other => other?,
        };
        let targets = withdraw_targets(event, &entered.events);
        self.tcg.withdraw(&targets).await.map_err(ImportError::from)
    }
}
