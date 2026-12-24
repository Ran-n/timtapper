/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 05:10:00.000000
+ Revised: 	2026/12/25 00:04:27.126849
*/

//! The owner's Upcoming tab (item 55): the stores the person has played at, and TCG+'s public search for the events
//! of the next four weeks near the one chosen. Nothing is stored from the search; the search's centre is a store's
//! place, never the person's.

use timtapper_prefs::{TCG_PLUS_UPCOMING_KM, TCG_PLUS_UPCOMING_STORE};
use timtapper_tcg_importer::{Found, ImportError};
use timtapper_tcg_plus::EventTab;
use timtapper_ui_tcg_plus::UpcomingView;

use super::kept::ENTERED;
use super::owner::{Owner, Reply, answer};
use super::upcoming::{Pick, centre_of, radius_of, search_of, view, window_end};

impl Owner {
    /// Serves the Upcoming command: the view, or the refusal in words.
    pub(super) async fn answer_upcoming(&mut self, reply: Reply<UpcomingView>) {
        let result = self.upcoming().await;
        answer(reply, self.settle_kept(result));
    }

    /// The Upcoming tab as it stands: the choices, and the events near the chosen store. A search that TCG+ refuses is
    /// an error, never an empty list.
    pub(super) async fn upcoming(&mut self) -> Result<UpcomingView, ImportError> {
        let centres = self.store.store_centres().map_err(ImportError::Store)?;
        let saved_store = self
            .settings
            .get(TCG_PLUS_UPCOMING_STORE)
            .filter(|text| !text.is_empty());
        let km = radius_of(self.settings.get(TCG_PLUS_UPCOMING_KM).as_deref());
        let chosen = centre_of(&centres, saved_store.as_deref());
        let today = timtapper_clock::today_local();
        let to = window_end(&today).unwrap_or_else(|| {
            tracing::error!("upcoming window can't be dated: searching today only");
            today.clone()
        });
        let window = (today.as_str(), to.as_str());
        let found = match chosen {
            Some(centre) => self.importer()?.search_events(&search_of(centre, km, window)).await?,
            None => Found::default(),
        };
        if self.entered_stale {
            self.refresh_tab(EventTab::Entered, ENTERED).await?;
            self.keep_store().await?;
            self.entered_stale = false;
        }
        let entered = self.entered_ids()?;
        Ok(view(
            &Pick {
                centres: &centres,
                chosen,
                km,
            },
            window,
            &found,
            &entered,
        ))
    }

    /// The TCG+ ids of the events the person is entered in (the kept list's entered tab).
    fn entered_ids(&self) -> Result<std::collections::BTreeSet<i64>, ImportError> {
        let entered = self.store.kept_tab(ENTERED).map_err(ImportError::Store)?;
        Ok(entered.events.iter().map(|event| event.tcg_id).collect())
    }
}
