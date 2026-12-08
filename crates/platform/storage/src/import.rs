/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.083729
+ Revised: 	2026/12/05 21:53:26.445782
*/

//! Restoring a backup: every event is replaced by the backup's, in one transaction, as `import_backup` in the
//! Python app does. Leaders and sets this install doesn't know yet are added as bare placeholders.

use rusqlite::{OptionalExtension, Transaction, params};
use timtapper_backup::{BackupError, BackupEvent, BackupRound, parse_backup};
use timtapper_events::{Game, GameResult, Kind, StoreError};

use crate::SqliteStore;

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
use crate::store::db_error;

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
    tx.execute_batch("DELETE FROM game; DELETE FROM \"match\"; DELETE FROM event;")?;
    for ev in events {
        let event_id = insert_event(tx, ev)?;
        for (round_no, round) in (1..).zip(&ev.rounds) {
            insert_round(tx, event_id, round_no, round)?;
        }
    }
    Ok(())
}

fn insert_event(tx: &Transaction, ev: &BackupEvent) -> rusqlite::Result<i64> {
    let type_id: i64 = tx.query_row(
        "SELECT id FROM event_type WHERE \"key\" = ?1",
        [ev.event_type.key()],
        |r| r.get(0),
    )?;
    let leader_id = ev.leader.as_deref().map(|code| leader_id(tx, code)).transpose()?;
    let set_id = ev.set.as_deref().map(|code| set_id(tx, code)).transpose()?;
    tx.execute(
        "INSERT INTO event (name, event_type_id, date, leader_id, notes, placement, players, dropped, set_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            ev.name,
            type_id,
            ev.date,
            leader_id,
            ev.notes,
            ev.placement,
            ev.players,
            ev.dropped,
            set_id
        ],
    )?;
    Ok(tx.last_insert_rowid())
}

fn insert_round(tx: &Transaction, event_id: i64, round_no: u32, round: &BackupRound) -> rusqlite::Result<()> {
    let opponent = round.opponent.as_deref().map(|code| leader_id(tx, code)).transpose()?;
    tx.execute(
        "INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            event_id,
            round_no,
            round.kind.key(),
            opponent,
            round.best_of,
            round.notes
        ],
    )?;
    if round.kind == Kind::Bye {
        return Ok(());
    }
    let match_id = tx.last_insert_rowid();
    // every game of the best-of exists, as the app keeps them; ones the file lacks stay empty
    for game_no in 1..=round.best_of {
        let game = round
            .games
            .iter()
            .find(|g| g.game_no == game_no)
            .copied()
            .unwrap_or(Game {
                game_no,
                ..Game::default()
            });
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
