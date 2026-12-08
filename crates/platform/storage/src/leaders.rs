/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:24.809772
+ Revised: 	2026/12/02 21:15:24.809772
*/

//! The leader catalogue's tables (`leader`, `card_set`, `leader_color`): [`LeaderStore`] for [`SqliteStore`], as
//! `catalog/repository.py`'s `LeaderRepository` writes and reads them.

use std::collections::{BTreeMap, HashMap};

use rusqlite::Connection;
use timtapper_catalog::{Leader, LeaderRecord, LeaderStore, Upserted};
use timtapper_events::StoreError;

use crate::{
    SqliteStore,
    store::db_error,
    write_leaders::{set_release, upsert},
};

impl LeaderStore for SqliteStore {
    type Error = StoreError;

    fn upsert_leaders(&mut self, records: &[LeaderRecord]) -> Result<Upserted, StoreError> {
        let upserted = self.in_transaction(|tx| upsert(tx, records))?;
        tracing::info!(
            added = upserted.added,
            updated = upserted.updated,
            "leader catalogue synced"
        );
        Ok(upserted)
    }

    fn set_releases(&mut self, releases: &BTreeMap<String, String>) -> Result<usize, StoreError> {
        let changed = self.in_transaction(|tx| {
            let mut changed = 0;
            for (code, day) in releases {
                changed += set_release(tx, code, day)?;
            }
            Ok(changed)
        })?;
        if changed > 0 {
            tracing::info!(changed, "set release dates stored");
        }
        Ok(changed)
    }

    fn release_dates(&self) -> Result<BTreeMap<String, String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT code, release_date FROM card_set WHERE release_date IS NOT NULL")
            .map_err(|e| db_error(&e))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| db_error(&e))?;
        rows.collect::<Result<_, _>>().map_err(|e| db_error(&e))
    }

    fn leaders(&self) -> Result<Vec<Leader>, StoreError> {
        read_leaders(&self.conn).map_err(|e| db_error(&e))
    }
}

const LEADERS: &str = "SELECT l.id, l.code, l.name, s.code FROM leader l LEFT JOIN card_set s ON s.id = l.set_id \
    LEFT JOIN (SELECT opponent_leader_id AS leader_id, COUNT(*) AS plays FROM \"match\" GROUP BY opponent_leader_id) p \
    ON p.leader_id = l.id ORDER BY COALESCE(p.plays, 0) DESC, l.name, l.code";

fn read_leaders(conn: &Connection) -> rusqlite::Result<Vec<Leader>> {
    let mut colors: HashMap<i64, Vec<String>> = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT lc.leader_id, c.name FROM leader_color lc JOIN color c ON c.id = lc.color_id ORDER BY lc.rowid",
    )?;
    for link in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (leader, color) = link?;
        colors.entry(leader).or_default().push(color);
    }
    let mut stmt = conn.prepare(LEADERS)?;
    let rows = stmt.query_map([], |r| {
        Ok(Leader {
            id: r.get(0)?,
            code: r.get(1)?,
            name: r.get(2)?,
            set_code: r.get(3)?,
            colors: Vec::new(),
        })
    })?;
    rows.map(|row| {
        row.map(|mut leader| {
            leader.colors = colors.remove(&leader.id).unwrap_or_default();
            leader
        })
    })
    .collect()
}
