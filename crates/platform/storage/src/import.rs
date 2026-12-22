/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.083729
+ Revised: 	2026/12/22 19:47:45.417598
*/

//! Restoring a backup: every event is replaced by the backup's, in one transaction, as `import_backup` in the
//! Python app does. Leaders and sets this install doesn't know yet are added as bare placeholders.

use rusqlite::{OptionalExtension, Transaction, params};
use timtapper_backup::{BackupError, BackupEvent, BackupRound, BackupStanding, parse_backup};
use timtapper_events::{GameResult, Kind, Source, StoreError};

use crate::lookup::event_type_id;
use crate::store::db_error;
use crate::{SqliteStore, migrate, standings};

/// Why a backup wasn't restored; nothing was changed either way.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    /// The file is no valid backup; the error says where and why, in any language.
    #[error(transparent)]
    Invalid(#[from] BackupError),
    /// The database refused the write.
    #[error(transparent)]
    Store(#[from] StoreError),
}

impl SqliteStore {
    /// Replace every event with the backup's. Returns how many events were restored.
    ///
    /// # Errors
    /// [`ImportError::Invalid`] when the file is no valid backup; [`ImportError::Store`] when the write fails.
    /// Nothing is changed either way.
    pub fn import_backup(&mut self, data: &[u8]) -> Result<usize, ImportError> {
        let events = parse_backup(data)?;
        let tx = self.conn.transaction().map_err(|e| db_error(&e))?;
        replace_events(&tx, &events).map_err(|e| db_error(&e))?;
        tx.commit().map_err(|e| db_error(&e))?;
        tracing::info!(count = events.len(), "restored events from backup");
        Ok(events.len())
    }
}

fn replace_events(tx: &Transaction, events: &[BackupEvent]) -> rusqlite::Result<()> {
    // an older database may hold more rounds than the app adds, and its backup must restore whole: the round cap is
    // taken off while the events are written, and put back after
    tx.execute_batch(
        "DROP TRIGGER trg_match_round_cap; DELETE FROM user_edit; DELETE FROM standing; DELETE FROM game;
         DELETE FROM \"match\"; DELETE FROM event;",
    )?;
    // a file older than version 5 says nothing about finished events: those dated before today are finished
    let today = timtapper_clock::today_local();
    for ev in events {
        let event_id = insert_event(tx, ev, &today)?;
        for (round_no, round) in (1..).zip(&ev.rounds) {
            insert_round(tx, event_id, round_no, round)?;
        }
        insert_standings(tx, event_id, &ev.origin.standings)?;
    }
    tx.execute_batch(&migrate::round_cap_trigger())
}

fn insert_event(tx: &Transaction, ev: &BackupEvent, today: &str) -> rusqlite::Result<i64> {
    let type_id = event_type_id(tx, ev.event_type)?;
    let leader_id = ev.leader.as_deref().map(|code| leader_id(tx, code)).transpose()?;
    let set_id = ev.set.as_deref().map(|code| set_id(tx, code)).transpose()?;
    tx.execute(
        "INSERT INTO event (name, event_type_id, date, leader_id, notes, placement, players, dropped, finished, store,
            set_id, source, tcg_plus_event_id, refreshed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            ev.name,
            type_id,
            ev.date,
            leader_id,
            ev.notes,
            ev.placement,
            ev.players,
            ev.dropped,
            ev.finished.unwrap_or_else(|| ev.date.as_str() < today),
            ev.store,
            set_id,
            ev.origin.source.key(),
            ev.origin.tcg_plus_event_id,
            ev.origin.refreshed_at
        ],
    )?;
    let id = tx.last_insert_rowid();
    // a typed event's marks are its finished state only (a reopen the day rule must respect)
    for field in &ev.origin.user_set {
        insert_mark(tx, "event", id, field.key())?;
    }
    Ok(id)
}

fn insert_round(tx: &Transaction, event_id: i64, round_no: u32, round: &BackupRound) -> rusqlite::Result<()> {
    let opponent = round.opponent.as_deref().map(|code| leader_id(tx, code)).transpose()?;
    tx.execute(
        "INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of, notes, source, table_no,
            opponent_name, opponent_member)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            event_id,
            round_no,
            round.kind.key(),
            opponent,
            round.best_of,
            round.notes,
            round.origin.source.key(),
            round.origin.table_no,
            round.origin.opponent_name,
            round.origin.opponent_member
        ],
    )?;
    let match_id = tx.last_insert_rowid();
    if round.origin.source == Source::TcgPlus {
        for field in &round.origin.user_set {
            insert_mark(tx, "match", match_id, &field.key())?;
        }
    }
    if round.kind != Kind::Bye {
        insert_games(tx, match_id, round)?;
    }
    Ok(())
}

/// The games of a played round: one row per game number of its best of, the ones the file lacks left empty.
fn insert_games(tx: &Transaction, match_id: i64, round: &BackupRound) -> rusqlite::Result<()> {
    for game_no in 1..=round.best_of {
        let game = round
            .games
            .iter()
            .find(|g| g.game_no == game_no)
            .copied()
            .unwrap_or_default();
        tx.execute(
            "INSERT INTO game (match_id, game_no, result, went_first, chose_turn) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                match_id,
                game_no,
                game.result.map(GameResult::letter),
                game.went_first,
                game.chose_turn
            ],
        )?;
    }
    Ok(())
}

/// Each saved standings row of event `event_id`.
fn insert_standings(tx: &Transaction, event_id: i64, rows: &[BackupStanding]) -> rusqlite::Result<()> {
    for saved in rows {
        standings::insert(tx, event_id, saved.round_no, &saved.row)?;
    }
    Ok(())
}

/// Records one mark the restored row carries.
fn insert_mark(tx: &Transaction, entity: &str, id: i64, field: &str) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO user_edit (entity, entity_id, field) VALUES (?1, ?2, ?3)",
        params![entity, id, field],
    )
    .map(|_| ())
}

/// The id of the leader with `code`, adding a placeholder named after its code when unknown.
fn leader_id(tx: &Transaction, code: &str) -> rusqlite::Result<i64> {
    let known = tx
        .query_row("SELECT id FROM leader WHERE code = ?1", [code], |r| r.get(0))
        .optional()?;
    if let Some(id) = known {
        return Ok(id);
    }
    tracing::warn!(code, "unknown leader in the backup, adding a placeholder");
    tx.execute("INSERT INTO leader (code, name) VALUES (?1, ?1)", [code])?;
    Ok(tx.last_insert_rowid())
}

/// The id of the set with `code`, adding it when unknown.
fn set_id(tx: &Transaction, code: &str) -> rusqlite::Result<i64> {
    let known = tx
        .query_row("SELECT id FROM card_set WHERE code = ?1", [code], |r| r.get(0))
        .optional()?;
    if let Some(id) = known {
        return Ok(id);
    }
    tracing::warn!(code, "unknown set in the backup, adding it");
    tx.execute("INSERT INTO card_set (code) VALUES (?1)", [code])?;
    Ok(tx.last_insert_rowid())
}
