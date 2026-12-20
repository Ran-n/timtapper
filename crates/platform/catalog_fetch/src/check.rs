/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:20.281481
+ Revised: 	2026/12/20 17:15:18.390071
*/

//! The daily background check (`ui/leader_updates.py`'s `run_if_due`): ask for the set ids, update only when one is
//! new, otherwise ask again for release days still missing. Never fails: what happened is the outcome.

use std::collections::BTreeSet;

use timtapper_catalog::{LeaderStore, is_due, new_sources, set_codes, undated_main_sets};

use crate::{CatalogSource, PortraitFolder, SyncResult, Updater};

/// What the daily check last saw: when it ran (Unix seconds) and the set ids the catalogue covered then.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckState {
    /// The last successful check or update.
    pub checked: Option<i64>,
    /// The set ids the last update covered.
    pub sources: BTreeSet<String>,
    /// How many daily checks in a row synced again for portraits that didn't download.
    pub portrait_retries: u32,
    /// A full sync is due whatever sets are new: the bundled list was installed over the database, so the online
    /// names it overwrote are fetched again. Cleared once a sync has run with every portrait, or once
    /// [`PORTRAIT_RETRIES`] daily checks in a row have synced again without getting them all; until then a sync that
    /// left portraits out keeps it, so the next check syncs again.
    pub resync: bool,
}

impl CheckState {
    /// Records a sync at `now`. A portrait that didn't download leaves the new sets unrecorded, so the next daily
    /// check syncs again and fetches the missing ones (those already there aren't downloaded again), up to
    /// [`PORTRAIT_RETRIES`] days in a row.
    pub fn synced(&mut self, result: &SyncResult, now: i64) {
        self.checked = Some(now);
        if result.failed_portraits > 0 && self.portrait_retries < PORTRAIT_RETRIES {
            // the resync flag stays as it was, so a check that would find nothing new still syncs and retries
            tracing::warn!(
                failed = result.failed_portraits,
                "portraits missing: fetched again at the next check"
            );
            self.portrait_retries += 1;
            return;
        }
        self.resync = false;
        if result.failed_portraits > 0 {
            tracing::warn!(
                failed = result.failed_portraits,
                "portraits still missing: no more daily retries"
            );
        }
        self.portrait_retries = 0;
        if let Some(ids) = &result.sources {
            self.sources.clone_from(ids);
        }
    }
}

/// How many daily checks sync again for portraits that didn't download before the sets are taken as covered (a
/// portrait missing for good, or one the person can still get with Settings' "Update leaders").
pub const PORTRAIT_RETRIES: u32 = 7;

/// What the daily check did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    /// Checked less than a day ago.
    NotDue,
    /// No new set; release days were asked again for main sets without one, and `written` says whether the store
    /// changed (a release day was added or corrected: the store is kept and the screens show it at once).
    Current {
        /// The store was written.
        written: bool,
    },
    /// New sets were out, or timtapper's own list had new leaders, and the catalogue was updated.
    Updated(SyncResult),
    /// The check or the update failed; the next start tries again.
    Failed(String),
}

impl<So: CatalogSource, P: PortraitFolder> Updater<'_, So, P> {
    /// The daily check: when due, asks for the set ids and updates only when one is new; otherwise asks again for
    /// release days of main sets without one. Never fails: a failure is the outcome, and `state` is left so the
    /// next start checks again.
    pub async fn run_if_due<St>(&self, store: &mut St, state: &mut CheckState, now: i64) -> CheckOutcome
    where
        St: LeaderStore,
        St::Error: std::fmt::Display,
    {
        if !is_due(state.checked, now) {
            return CheckOutcome::NotDue;
        }
        let remote = match self.source.sources().await {
            Ok(remote) => remote,
            Err(e) => return CheckOutcome::Failed(format!("background leader check skipped: {e}")),
        };
        let known: BTreeSet<String> = state.sources.iter().chain(&self.bundled.sources).cloned().collect();
        let fresh = new_sources(&known, &remote);
        if fresh.is_empty() && !state.resync {
            tracing::info!(sets = remote.len(), "leader catalogue is current");
            let written = self.date_undated_sets(store).await;
            state.checked = Some(now);
            return match self.official_leaders(store, state).await {
                Some(result) => CheckOutcome::Updated(result),
                None => CheckOutcome::Current { written },
            };
        }
        if fresh.is_empty() {
            tracing::info!("bundled leaders reinstalled: syncing every leader once");
        } else {
            tracing::info!(new = %fresh.join(", "), "new sets out, updating leaders");
        }
        match self.sync(store).await {
            Ok(result) => {
                state.synced(&result, now);
                CheckOutcome::Updated(result)
            }
            Err(e) => CheckOutcome::Failed(format!("background leader update failed: {e}")),
        }
    }

    /// Adds the leaders of timtapper's own list the store lacks, though no set is new; `None` when there are none. Never
    /// fails: a failure is logged. A portrait left out makes the next check a full sync, which fetches it.
    async fn official_leaders<St: LeaderStore>(&self, store: &mut St, state: &mut CheckState) -> Option<SyncResult>
    where
        St::Error: std::fmt::Display,
    {
        match self.add_official(store).await {
            Ok(added) => {
                state.resync = added.as_ref().is_some_and(|r| r.failed_portraits > 0);
                added
            }
            Err(e) => {
                tracing::warn!(error = %e, "timtapper's own leaders not added");
                None
            }
        }
    }

    /// Asks again for release days of the main sets synced before Limitless TCG dated them; whether the store was
    /// written. Never fails: a failure is logged.
    async fn date_undated_sets<St: LeaderStore>(&self, store: &mut St) -> bool
    where
        St::Error: std::fmt::Display,
    {
        let Some(before) = undated(store) else { return false };
        if before.is_empty() {
            return false;
        }
        tracing::info!(sets = %before.join(", "), "no release date yet, asking again");
        match self.refresh_release_dates(store).await {
            Ok(changed) => changed > 0,
            Err(e) => {
                tracing::warn!(error = %e, "set release dates not refreshed");
                false
            }
        }
    }
}

/// The main sets in `store` without a release day; `None` (logged) when the catalogue can't be read.
fn undated<St: LeaderStore>(store: &St) -> Option<Vec<String>>
where
    St::Error: std::fmt::Display,
{
    match (store.leaders(), store.release_dates()) {
        (Ok(leaders), Ok(releases)) => Some(undated_main_sets(&set_codes(&leaders), &releases)),
        (Err(e), _) | (_, Err(e)) => {
            tracing::warn!(error = %e, "could not read the catalogue to find undated sets");
            None
        }
    }
}
