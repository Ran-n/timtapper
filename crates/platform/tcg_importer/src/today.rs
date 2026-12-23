/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:37:40.240389
+ Revised: 	2026/12/23 00:51:56.188758
*/

//! The entered events read for today (item 52): the first page of TCG+'s entered tab, which the live follower imports and
//! follows on their day. Only the first page is read: an event starting today is among the newest entered ones.

use timtapper_tcg_plus::{EventPage, EventSummary, EventTab, Page, TcgPlusError};

use crate::{error::ImportError, importer::Importer, queue::Queue, token::TokenVault};

/// How many entered events the first page holds.
const FIRST_PAGE: u32 = 50;

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// The first page of the entered events, newest first. A sign-in TCG+ says has expired is renewed once, and the
    /// page asked again.
    ///
    /// # Errors
    /// [`ImportError`] when TCG+ refuses the page or the renewal fails.
    pub async fn entered_first_page(&mut self) -> Result<Vec<EventSummary>, ImportError> {
        let page = Page {
            limit: FIRST_PAGE,
            offset: 0,
        };
        let answer: EventPage = match self.tcg.my_events(EventTab::Entered, page).await {
            Err(TcgPlusError::SignedOut) => {
                self.renew().await?;
                self.tcg
                    .my_events(EventTab::Entered, page)
                    .await
                    .map_err(ImportError::from)?
            }
            other => other.map_err(ImportError::from)?,
        };
        Ok(answer.events)
    }
}
