/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:20.802091
+ Revised: 	2026/12/20 17:52:55.293518
*/

//! Bringing the catalogue up to date (`catalog/sync.py` and `ui/leader_updates.py`): leaders, the portraits new
//! leaders need (at most four downloads at once), the set ids, and release days. The daily check is in `check`.

use std::collections::BTreeSet;

use futures_util::{StreamExt, stream};
use timtapper_catalog::{
    Bundled, CatalogError, LeaderRecord, LeaderStore, official,
    portrait::{DEFAULT_FACE, Face, PortraitError, SIZE, crop, encode_webp},
};

use crate::{CatalogSource, PortraitFolder};

/// Portrait downloads at once: enough to finish a new set quickly, few enough for a phone connection.
pub const PORTRAIT_DOWNLOADS: usize = 4;

/// A finished portrait, whole: centred, as wide as the picture.
const WHOLE: Face = Face {
    cx: 0.5,
    cy: 0.5,
    side: 1.0,
};

/// What an update did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncResult {
    /// Leaders new to the catalogue.
    pub added: usize,
    /// Leaders that changed.
    pub updated: usize,
    /// Portraits that couldn't be downloaded; those leaders show their colours instead, and the next update retries.
    pub failed_portraits: usize,
    /// The set ids now covered; `None` when the set list couldn't be fetched this time.
    pub sources: Option<BTreeSet<String>>,
}

/// Why an update failed; nothing was stored.
#[derive(Debug, thiserror::Error)]
pub enum SyncError<E: std::fmt::Display> {
    /// The leaders couldn't be downloaded.
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    /// The database refused the write.
    #[error("{0}")]
    Store(E),
}

/// Updates the catalogue from a [`CatalogSource`] into a [`LeaderStore`], keeping portraits in a [`PortraitFolder`].
pub struct Updater<'a, So, P> {
    /// Where the catalogue is downloaded from.
    pub source: &'a So,
    /// Where downloaded portraits go.
    pub portraits: &'a P,
    /// The catalogue shipped with the app: its leaders have portraits already, its sets are known.
    pub bundled: &'a Bundled,
}

impl<So: CatalogSource, P: PortraitFolder> Updater<'_, So, P> {
    /// Timtapper's own list; empty (logged) when it can't be read, since the card lists alone still make an update.
    async fn official(&self) -> Vec<LeaderRecord> {
        self.source.official().await.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "timtapper's own leader list could not be read");
            Vec::new()
        })
    }

    /// Stores the leaders of timtapper's own list that `store` lacks, with their portraits; `None` when it lacks none.
    /// One of them whose portrait failed is fetched again by the next full update.
    ///
    /// # Errors
    /// The store can't be read or written.
    pub(crate) async fn add_official<St>(&self, store: &mut St) -> Result<Option<SyncResult>, St::Error>
    where
        St: LeaderStore,
    {
        let known: BTreeSet<String> = store.leaders()?.into_iter().map(|l| l.code).collect();
        let mut records = self.official().await;
        records.retain(|r| !known.contains(&r.code));
        if records.is_empty() {
            return Ok(None);
        }
        let upserted = store.upsert_leaders(&records)?;
        let codes: BTreeSet<String> = records.into_iter().map(|r| r.code).collect();
        let asked: Vec<&str> = codes.iter().map(String::as_str).collect();
        Ok(Some(SyncResult {
            added: upserted.added,
            updated: upserted.updated,
            failed_portraits: self.download_missing(&asked, &codes).await,
            sources: None,
        }))
    }

    /// A full update: leaders (the card lists', and timtapper's own list's that those lack), missing portraits, set ids,
    /// release days. A failure after the leaders are stored (portraits, set list, release days) is logged and counted,
    /// never fatal.
    ///
    /// # Errors
    /// [`SyncError`] when the leaders can't be downloaded or stored; nothing is changed then.
    pub async fn sync<St>(&self, store: &mut St) -> Result<SyncResult, SyncError<St::Error>>
    where
        St: LeaderStore,
        St::Error: std::fmt::Display,
    {
        let (records, unlisted) = official::merge(self.source.leaders().await?, self.official().await);
        let upserted = store.upsert_leaders(&records).map_err(SyncError::Store)?;
        let codes: Vec<&str> = records.iter().map(|r| r.code.as_str()).collect();
        let failed_portraits = self.download_missing(&codes, &unlisted).await;
        let sources = match self.source.sources().await {
            Ok(ids) => Some(ids),
            Err(e) => {
                tracing::warn!(error = %e, "leaders synced but the set list could not be fetched");
                None
            }
        };
        if let Err(e) = self.refresh_release_dates(store).await {
            tracing::warn!(error = %e, "leaders synced but the set release dates could not be fetched");
        }
        Ok(SyncResult {
            added: upserted.added,
            updated: upserted.updated,
            failed_portraits,
            sources,
        })
    }

    pub(crate) async fn refresh_release_dates<St: LeaderStore>(&self, store: &mut St) -> Result<usize, String>
    where
        St::Error: std::fmt::Display,
    {
        let releases = self.source.release_dates().await.map_err(|e| e.to_string())?;
        store.set_releases(&releases).map_err(|e| e.to_string())
    }

    /// Downloads the portraits of `codes` that neither ship with the app nor were downloaded before, those of
    /// `unlisted` from timtapper's own list; returns how many failed.
    async fn download_missing(&self, codes: &[&str], unlisted: &BTreeSet<String>) -> usize {
        let bundled: BTreeSet<&str> = self.bundled.leaders.iter().map(|l| l.code.as_str()).collect();
        let missing: Vec<&str> = codes
            .iter()
            .copied()
            .filter(|c| !bundled.contains(c) && !self.portraits.has(c))
            .collect();
        let outcomes: Vec<bool> = stream::iter(missing.iter().map(|code| self.download(code, unlisted)))
            .buffer_unordered(PORTRAIT_DOWNLOADS)
            .collect()
            .await;
        let failed = outcomes.iter().filter(|ok| !**ok).count();
        if !missing.is_empty() {
            tracing::info!(downloaded = missing.len() - failed, failed, "portraits");
        }
        failed
    }

    async fn download(&self, code: &str, unlisted: &BTreeSet<String>) -> bool {
        // a finished portrait is drawn again too, so only a real picture is kept
        let (picture, face) = if unlisted.contains(code) {
            (self.source.official_portrait(code).await, WHOLE)
        } else {
            (self.source.card_image(code).await, DEFAULT_FACE)
        };
        let saved = picture
            .map_err(|e| e.to_string())
            .and_then(|bytes| portrait(&bytes, face).map_err(|e| e.to_string()))
            .and_then(|webp| self.portraits.save(code, &webp));
        if let Err(e) = &saved {
            tracing::warn!(code, error = %e, "portrait not saved");
        }
        saved.is_ok()
    }
}

/// The square `face` of `picture` as a portrait file.
fn portrait(picture: &[u8], face: Face) -> Result<Vec<u8>, PortraitError> {
    encode_webp(&crop(picture, &[face], SIZE)?)
}
