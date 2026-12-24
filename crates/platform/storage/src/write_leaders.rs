/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:25.727379
+ Revised: 	2026/12/25 00:04:28.004846
*/

//! Writing the leader catalogue: new and changed leaders with their colours, new and renamed sets, set release
//! days. Called inside [`crate::SqliteStore`]'s transactions.

use std::collections::{BTreeSet, HashMap};

use rusqlite::{Connection, OptionalExtension, params};
use timtapper_catalog::{LeaderRecord, Upserted};
use timtapper_events::StoreError;

use crate::store::db_error;

/// A leader row as stored: its id, name, set and colour ids.
struct Row {
    id: i64,
    name: String,
    set_id: Option<i64>,
    colors: BTreeSet<i64>,
}

/// The colour ids of a leader's colour names. A name the colour table doesn't hold is logged and left out: the
/// catalogue then shows that colour as unknown ([`timtapper_catalog::leader_hues`]) rather than failing the update.
fn wanted_colors(code: &str, names: &[String], ids: &HashMap<String, i64>) -> Vec<i64> {
    names
        .iter()
        .filter_map(|name| {
            let id = ids.get(name).copied();
            if id.is_none() {
                tracing::warn!(
                    code,
                    colour = name,
                    "a leader's colour isn't in the colour table: not stored"
                );
            }
            id
        })
        .collect()
}

/// The name a stored leader has after `rec`: a source that gives no name sends the code in its place, which never
/// replaces the name already stored.
fn name_to_keep<'a>(row: &'a Row, rec: &'a LeaderRecord) -> &'a str {
    if rec.name == rec.code { &row.name } else { &rec.name }
}

pub(crate) fn upsert(conn: &Connection, records: &[LeaderRecord]) -> Result<Upserted, StoreError> {
    let colors = color_ids(conn)?;
    let mut existing = stored_leaders(conn)?;
    let mut upserted = Upserted::default();
    for rec in records {
        let set_id = ensure_set(conn, rec)?;
        let wanted = wanted_colors(&rec.code, &rec.colors, &colors);
        match existing.get(&rec.code) {
            None => {
                let id = insert_leader(conn, rec, set_id)?;
                write_colors(conn, id, &wanted)?;
                existing.insert(
                    rec.code.clone(),
                    Row {
                        id,
                        name: rec.name.clone(),
                        set_id: Some(set_id),
                        colors: wanted.iter().copied().collect(),
                    },
                );
                upserted.added += 1;
            }
            Some(row)
                if row.name != name_to_keep(row, rec)
                    || row.set_id != Some(set_id)
                    || row.colors != wanted.iter().copied().collect() =>
            {
                conn.execute(
                    "UPDATE leader SET name = ?1, set_id = ?2 WHERE id = ?3",
                    params![name_to_keep(row, rec), set_id, row.id],
                )
                .map_err(|e| db_error(&e))?;
                write_colors(conn, row.id, &wanted)?;
                upserted.updated += 1;
            }
            Some(_) => {}
        }
    }
    Ok(upserted)
}

fn color_ids(conn: &Connection) -> Result<HashMap<String, i64>, StoreError> {
    let mut stmt = conn.prepare("SELECT name, id FROM color").map_err(|e| db_error(&e))?;
    let rows = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(|e| db_error(&e))?;
    rows.collect::<Result<_, _>>().map_err(|e| db_error(&e))
}

fn stored_leaders(conn: &Connection) -> Result<HashMap<String, Row>, StoreError> {
    let mut leaders = HashMap::new();
    let mut stmt = conn
        .prepare("SELECT code, id, name, set_id FROM leader")
        .map_err(|e| db_error(&e))?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                Row {
                    id: r.get(1)?,
                    name: r.get(2)?,
                    set_id: r.get(3)?,
                    colors: BTreeSet::new(),
                },
            ))
        })
        .map_err(|e| db_error(&e))?;
    let mut by_id = HashMap::new();
    for row in rows {
        let (code, row) = row.map_err(|e| db_error(&e))?;
        by_id.insert(row.id, code.clone());
        leaders.insert(code, row);
    }
    let mut stmt = conn
        .prepare("SELECT leader_id, color_id FROM leader_color")
        .map_err(|e| db_error(&e))?;
    let links = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
        .map_err(|e| db_error(&e))?;
    for link in links {
        let (leader, color) = link.map_err(|e| db_error(&e))?;
        if let Some(row) = by_id.get(&leader).and_then(|code| leaders.get_mut(code)) {
            row.colors.insert(color);
        }
    }
    Ok(leaders)
}

/// The id of `rec`'s set, created when new and renamed when the list names it differently.
fn ensure_set(conn: &Connection, rec: &LeaderRecord) -> Result<i64, StoreError> {
    let found: Option<(i64, Option<String>)> = conn
        .query_row("SELECT id, name FROM card_set WHERE code = ?1", [&rec.set_code], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .map_err(|e| db_error(&e))?;
    match found {
        None => {
            conn.execute(
                "INSERT INTO card_set (code, name) VALUES (?1, ?2)",
                params![rec.set_code, rec.set_name],
            )
            .map_err(|e| db_error(&e))?;
            Ok(conn.last_insert_rowid())
        }
        Some((id, name)) => {
            if rec.set_name.is_some() && name != rec.set_name {
                conn.execute("UPDATE card_set SET name = ?1 WHERE id = ?2", params![rec.set_name, id])
                    .map_err(|e| db_error(&e))?;
            }
            Ok(id)
        }
    }
}

fn insert_leader(conn: &Connection, rec: &LeaderRecord, set_id: i64) -> Result<i64, StoreError> {
    conn.execute(
        "INSERT INTO leader (code, name, set_id) VALUES (?1, ?2, ?3)",
        params![rec.code, rec.name, set_id],
    )
    .map_err(|e| db_error(&e))?;
    Ok(conn.last_insert_rowid())
}

/// Replaces leader `id`'s colours with `colors`, in the card's order.
fn write_colors(conn: &Connection, id: i64, colors: &[i64]) -> Result<(), StoreError> {
    conn.execute("DELETE FROM leader_color WHERE leader_id = ?1", [id])
        .map_err(|e| db_error(&e))?;
    for color in colors {
        conn.execute(
            "INSERT INTO leader_color (leader_id, color_id) VALUES (?1, ?2)",
            [id, *color],
        )
        .map_err(|e| db_error(&e))?;
    }
    Ok(())
}

/// Stores set `code`'s release `day`; 1 when that changed something, 0 when it was already so.
pub(crate) fn set_release(conn: &Connection, code: &str, day: &str) -> Result<usize, StoreError> {
    let found: Option<(i64, Option<String>)> = conn
        .query_row("SELECT id, release_date FROM card_set WHERE code = ?1", [code], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .map_err(|e| db_error(&e))?;
    let sql = match found {
        None => "INSERT INTO card_set (code, release_date) VALUES (?1, ?2)",
        Some((_, stored)) if stored.as_deref() == Some(day) => return Ok(0),
        Some(_) => "UPDATE card_set SET release_date = ?2 WHERE code = ?1",
    };
    conn.execute(sql, [code, day]).map_err(|e| db_error(&e))?;
    Ok(1)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::wanted_colors;

    #[test]
    fn a_colour_the_table_lacks_is_left_out_and_the_known_ones_kept() {
        let ids = HashMap::from([("Red".to_owned(), 1), ("Green".to_owned(), 2)]);
        let names = ["Red".to_owned(), "Teal".to_owned(), "Green".to_owned()];
        assert_eq!(wanted_colors("OP01-001", &names, &ids), [1, 2]);
    }
}
