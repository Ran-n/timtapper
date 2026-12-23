/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:40.736599
+ Revised: 	2026/12/23 04:00:46.713232
*/

//! Upgrading a 0006 database (the Python app's, or a fresh install's schema) to 0007: the rebuild in `migrate_0007.sql`,
//! run in one transaction with foreign keys off, then the triggers that keep the new rules. An upgrade that fails
//! changes nothing: the file stays at 0006 and the error says why.

use rusqlite::{Connection, TransactionBehavior};
use timtapper_events::{ROUNDS_MAX, StoreError};

use crate::store::db_error;

/// The rebuild of the tables with new rules (see `migrate_0007.sql`).
const REBUILD: &str = include_str!("migrate_0007.sql");

/// The most rounds an event holds from 0007 on: a round added past it is refused, whatever writes it. A restore of a
/// backup (more rounds than this, from an older database) drops it while it writes, then makes it again.
pub(crate) fn round_cap_trigger() -> String {
    format!(
        "CREATE TRIGGER trg_match_round_cap BEFORE INSERT ON \"match\"
         WHEN (SELECT count(*) FROM \"match\" WHERE event_id = NEW.event_id) >= {ROUNDS_MAX}
         BEGIN SELECT RAISE(ABORT, 'an event holds at most {ROUNDS_MAX} rounds'); END;"
    )
}

/// The other triggers of 0007: a game past its round's best of, a best of shrunk over its games, and the marks of a
/// deleted event or round removed with it (a cascade deletes rows too, and fires these).
const TRIGGERS: &str = "
CREATE TRIGGER trg_game_past_best_of BEFORE INSERT ON game
WHEN NEW.game_no > (SELECT best_of FROM \"match\" WHERE id = NEW.match_id)
BEGIN SELECT RAISE(ABORT, 'a game lies past the best of its round'); END;

CREATE TRIGGER trg_match_best_of_over_games BEFORE UPDATE OF best_of ON \"match\"
WHEN EXISTS (SELECT 1 FROM game WHERE match_id = NEW.id AND game_no > NEW.best_of)
BEGIN SELECT RAISE(ABORT, 'a round keeps a game past its best of'); END;

CREATE TRIGGER trg_event_deleted_marks AFTER DELETE ON event
BEGIN DELETE FROM user_edit WHERE entity = 'event' AND entity_id = OLD.id; END;

CREATE TRIGGER trg_match_deleted_marks AFTER DELETE ON \"match\"
BEGIN DELETE FROM user_edit WHERE entity = 'match' AND entity_id = OLD.id; END;
";

/// The 0008 changes (`migrate_0008.sql`).
const REVISION_0008: &str = include_str!("migrate_0008.sql");

/// The 0009 changes (`migrate_0009.sql`): the kept TCG+ list's tables.
const REVISION_0009: &str = include_str!("migrate_0009.sql");

/// Upgrades `conn` from 0007 to 0008 in one transaction. `today` (the local day, `YYYY-MM-DD`) finishes every event
/// dated before it: past events arrive closed, and events of today or later stay in progress.
///
/// # Errors
/// [`StoreError::Database`] when the upgrade is refused; nothing is changed.
pub(crate) fn to_0008(conn: &mut Connection, today: &str) -> Result<(), StoreError> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| db_error(&e))?;
    let finished = tx
        .execute_batch(REVISION_0008)
        .and_then(|()| tx.execute("UPDATE event SET finished = 1 WHERE date < ?1", [today]));
    if let Err(e) = finished {
        tracing::error!(error = %e, "upgrade to schema revision 0008 refused: nothing changed");
        return Err(StoreError::Database(format!(
            "the database could not be upgraded to schema revision 0008, so nothing changed: {e}"
        )));
    }
    tx.commit().map_err(|e| db_error(&e))?;
    tracing::info!("database upgraded to schema revision 0008");
    Ok(())
}

/// Upgrades `conn` from 0008 to 0009 in one transaction: the kept TCG+ list's two tables (`migrate_0009.sql`).
///
/// # Errors
/// [`StoreError::Database`] when the upgrade is refused; nothing is changed.
pub(crate) fn to_0009(conn: &mut Connection) -> Result<(), StoreError> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| db_error(&e))?;
    if let Err(e) = tx.execute_batch(REVISION_0009) {
        tracing::error!(error = %e, "upgrade to schema revision 0009 refused: nothing changed");
        return Err(StoreError::Database(format!(
            "the database could not be upgraded to schema revision 0009, so nothing changed: {e}"
        )));
    }
    tx.commit().map_err(|e| db_error(&e))?;
    tracing::info!("database upgraded to schema revision 0009");
    Ok(())
}

/// The 0010 changes (`migrate_0010.sql`): the `opponent_name` mark on `user_edit`.
const REVISION_0010: &str = include_str!("migrate_0010.sql");

/// Upgrades `conn` from 0009 to 0010 in one transaction (`migrate_0010.sql`).
///
/// # Errors
/// [`StoreError::Database`] when the upgrade is refused; nothing is changed.
pub(crate) fn to_0010(conn: &mut Connection) -> Result<(), StoreError> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| db_error(&e))?;
    if let Err(e) = tx.execute_batch(REVISION_0010) {
        tracing::error!(error = %e, "upgrade to schema revision 0010 refused: nothing changed");
        return Err(StoreError::Database(format!(
            "the database could not be upgraded to schema revision 0010, so nothing changed: {e}"
        )));
    }
    tx.commit().map_err(|e| db_error(&e))?;
    tracing::info!("database upgraded to schema revision 0010");
    Ok(())
}

/// The 0011 changes (`migrate_0011.sql`): the place of each store for the Upcoming search.
const REVISION_0011: &str = include_str!("migrate_0011.sql");

/// Upgrades `conn` from 0009 to 0011 in one transaction: the store places table (`migrate_0011.sql`).
///
/// # Errors
/// [`StoreError::Database`] when the upgrade is refused; nothing is changed.
pub(crate) fn to_0011(conn: &mut Connection) -> Result<(), StoreError> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| db_error(&e))?;
    if let Err(e) = tx.execute_batch(REVISION_0011) {
        tracing::error!(error = %e, "upgrade to schema revision 0011 refused: nothing changed");
        return Err(StoreError::Database(format!(
            "the database could not be upgraded to schema revision 0011, so nothing changed: {e}"
        )));
    }
    tx.commit().map_err(|e| db_error(&e))?;
    tracing::info!("database upgraded to schema revision 0011");
    Ok(())
}

/// Upgrades `conn` from 0006 to 0007. Foreign keys are off while the tables are rebuilt and on again afterwards,
/// whether the upgrade worked or not.
///
/// # Errors
/// [`StoreError::Database`] when a row breaks a new rule (named by SQLite) or the database refuses; nothing is changed.
pub(crate) fn to_0007(conn: &mut Connection) -> Result<(), StoreError> {
    conn.pragma_update(None, "foreign_keys", false)
        .map_err(|e| db_error(&e))?;
    let outcome = run(conn);
    let restored = conn.pragma_update(None, "foreign_keys", true).map_err(|e| db_error(&e));
    outcome.and(restored)?;
    tracing::info!("database upgraded to schema revision 0007");
    Ok(())
}

fn run(conn: &mut Connection) -> Result<(), StoreError> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| db_error(&e))?;
    let script = format!("{REBUILD}\n{}\n{TRIGGERS}", round_cap_trigger());
    if let Err(e) = tx.execute_batch(&script) {
        tracing::error!(error = %e, "upgrade to schema revision 0007 refused: nothing changed");
        return Err(StoreError::Database(format!(
            "the database could not be upgraded to schema revision 0007, so nothing changed: {e}"
        )));
    }
    let broken = {
        let mut stmt = tx.prepare("PRAGMA foreign_key_check").map_err(|e| db_error(&e))?;
        let mut rows = stmt.query([]).map_err(|e| db_error(&e))?;
        rows.next().map_err(|e| db_error(&e))?.is_some()
    };
    if broken {
        return Err(StoreError::Database(
            "the upgrade to schema revision 0007 left a dangling reference, so nothing changed".into(),
        ));
    }
    tx.commit().map_err(|e| db_error(&e))
}
