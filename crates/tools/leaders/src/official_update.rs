/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:00:22.679677
+ Revised: 	2026/12/22 20:00:22.679677
*/

//! The daily job's work (`timtapper-leaders official`): the leaders Bandai's card list shows on its newest sets that
//! the card API doesn't list yet go into the official list (`official_leaders.json`), with their portraits; the ones
//! the card API lists now leave it. Nothing is written by [`plan`]; [`apply`] writes the plan.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::time::Duration;

use timtapper_catalog::LeaderRecord;
use timtapper_catalog_fetch::{CatalogSource, HttpSource};

use crate::bandai;
use crate::build::{self, Paths};

/// How many of the newest sets of each kind (main boosters, starter decks) are read on each run.
pub const NEWEST_PER_KIND: usize = 2;
/// The official list's file, in the builder's data folder.
const LIST_FILE: &str = "official_leaders.json";

/// Reads a card list page (the job asks one at a time).
pub trait PageSource {
    /// The page's text.
    fn page(&self, url: &str) -> impl Future<Output = Result<String, String>>;
}

impl PageSource for HttpSource {
    async fn page(&self, url: &str) -> Result<String, String> {
        self.text_page(url).await.map_err(|e| e.to_string())
    }
}

/// What a run changes: the leaders added (their portraits are made), the codes taken out, and the whole new list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Leaders the card API lacks, read from Bandai's pages just now.
    pub added: Vec<LeaderRecord>,
    /// Codes the official list had and the card API lists now.
    pub removed: Vec<String>,
    /// The official list after the run, sorted by code.
    pub list: Vec<LeaderRecord>,
}

impl Plan {
    /// Whether the official list would change.
    #[must_use]
    pub fn changes(&self) -> bool {
        !self.added.is_empty() || !self.removed.is_empty()
    }
}

/// Reads the newest sets' pages (one at a time, `pause` apart) and compares their leaders with the card API's and
/// with `current`, the official list as it is.
///
/// # Errors
/// The menu or a set's page can't be read or isn't a card list, or the card API's leaders can't be fetched.
pub async fn plan<P, C>(pages: &P, api: &C, current: Vec<LeaderRecord>, pause: Duration) -> Result<Plan, String>
where
    P: PageSource,
    C: CatalogSource,
{
    let found = read_newest(pages, pause).await?;
    let listed = api
        .leaders()
        .await
        .map_err(|e| format!("the card API's leaders: {e}"))?;
    let listed: BTreeSet<String> = listed.into_iter().map(|leader| leader.code).collect();
    Ok(compare(found, &listed, current))
}

/// The leaders on the newest menu sets' pages.
async fn read_newest<P: PageSource>(pages: &P, pause: Duration) -> Result<Vec<LeaderRecord>, String> {
    let menu = bandai::set_options(&pages.page(bandai::LIST_URL).await?)?;
    let mut found = Vec::new();
    for set in bandai::newest(&menu, NEWEST_PER_KIND) {
        tokio::time::sleep(pause).await;
        let page = pages.page(&set.url()).await?;
        found.extend(bandai::leaders(&page, set)?);
    }
    Ok(found)
}

/// The plan from what was read: `found` minus the listed ones, added to `current` minus the listed ones.
fn compare(found: Vec<LeaderRecord>, listed: &BTreeSet<String>, current: Vec<LeaderRecord>) -> Plan {
    let (removed, mut list): (Vec<LeaderRecord>, Vec<LeaderRecord>) =
        current.into_iter().partition(|leader| listed.contains(&leader.code));
    let mut known: BTreeSet<String> = list.iter().map(|leader| leader.code.clone()).collect();
    let mut added = BTreeMap::new();
    for leader in found {
        if !listed.contains(&leader.code) && known.insert(leader.code.clone()) {
            added.insert(leader.code.clone(), leader);
        }
    }
    let added: Vec<LeaderRecord> = added.into_values().collect();
    list.extend(added.iter().cloned());
    list.sort_by(|a, b| a.code.cmp(&b.code));
    Plan {
        added,
        removed: removed.into_iter().map(|leader| leader.code).collect(),
        list,
    }
}

/// Writes `plan`: the added leaders' portraits first (the default crop unless the placements have one), then the
/// official list, so the list never names a leader without its file. A portrait that fails stops the write.
///
/// # Errors
/// A portrait can't be made or the list can't be written.
pub async fn apply<C: CatalogSource>(plan: &Plan, paths: &Paths, official: &C) -> Result<(), String> {
    for leader in &plan.added {
        build::make_portrait(official, paths, &leader.code)
            .await
            .map_err(|e| format!("{}: {e}", leader.code))?;
    }
    let mut json = serde_json::to_string_pretty(&plan.list).map_err(|e| e.to_string())?;
    json.push('\n');
    build::write(&paths.data.join(LIST_FILE), json.as_bytes())
}
