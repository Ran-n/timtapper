/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.318893
+ Revised: 	2026/12/23 04:00:46.918192
*/

//! Opening the database: a file on disk, or (on the web) bytes loaded from the browser's storage.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension};
use timtapper_events::StoreError;

use crate::migrate;

/// The schema revision this app reads and writes: 0007, the Python app's 0006 plus the TCG+ import tables and rules.
pub const SCHEMA_REVISION: &str = "0011";

/// The schema a fresh install starts from: the Python app's at revision 0006, with its seeded lookup rows (then upgraded).
const SCHEMA: &str = include_str!("schema.sql");

/// The app's SQLite database.
pub struct SqliteStore {
    pub(crate) conn: Connection,
}

pub(crate) fn db_error(err: &rusqlite::Error) -> StoreError {
    StoreError::Database(err.to_string())
}

impl SqliteStore {
    /// Open the database file at `path` in place.
    ///
    /// # Errors
    /// [`StoreError::Incompatible`] when it isn't a timtapper database at [`SCHEMA_REVISION`];
    /// [`StoreError::Database`] when SQLite can't open it.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path).map_err(|e| db_error(&e))?;
        tracing::info!(path = %path.display(), "database opened");
        Self::checked(conn)
    }

    /// Open the database at `path`, creating it with the 0006 schema when no file is there (a fresh install) or the
    /// file holds no tables (a first start that stopped before its schema was written: the schema goes in one
    /// transaction, so it is all there or none of it).
    ///
    /// # Errors
    /// As [`SqliteStore::open`].
    pub fn open_or_create(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path).map_err(|e| db_error(&e))?;
        let tables: i64 = conn
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get(0))
            .map_err(|e| db_error(&e))?;
        if tables > 0 {
            tracing::info!(path = %path.display(), "database opened");
            return Self::checked(conn);
        }
        create_schema(&conn).map_err(|e| db_error(&e))?;
        tracing::info!(path = %path.display(), "new database created");
        Self::checked(conn)
    }

    /// A new, empty database in memory (the web build's first visit).
    ///
    /// # Errors
    /// [`StoreError::Database`] when SQLite fails.
    pub fn create_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory().map_err(|e| db_error(&e))?;
        create_schema(&conn).map_err(|e| db_error(&e))?;
        Self::checked(conn)
    }

    /// A database held in memory, loaded from the bytes of a database file (the web build's IndexedDB copy).
    ///
    /// # Errors
    /// As [`SqliteStore::open`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, StoreError> {
        let mut conn = Connection::open_in_memory().map_err(|e| db_error(&e))?;
        conn.deserialize_read_exact(rusqlite::MAIN_DB, bytes, bytes.len(), false)
            .map_err(|e| db_error(&e))?;
        Self::checked(conn)
    }

    /// The whole database as the bytes of a database file, to save back to the browser's storage.
    ///
    /// # Errors
    /// [`StoreError::Database`] when SQLite can't write it out.
    pub fn to_bytes(&mut self) -> Result<Vec<u8>, StoreError> {
        let data = self.conn.serialize(rusqlite::MAIN_DB).map_err(|e| db_error(&e))?;
        Ok(data.to_vec())
    }

    fn checked(mut conn: Connection) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", true)
            .map_err(|e| db_error(&e))?;
        let revision: Option<String> = conn
            .query_row("SELECT version_num FROM alembic_version", [], |row| row.get(0))
            .optional()
            .map_err(|e| StoreError::Incompatible(e.to_string()))?;
        match revision.as_deref() {
            Some(SCHEMA_REVISION) => Ok(Self { conn }),
            Some(rev @ ("0006" | "0007" | "0008" | "0009" | "0010")) => {
                if rev == "0006" {
                    migrate::to_0007(&mut conn)?;
                }
                if rev < "0008" {
                    migrate::to_0008(&mut conn, &timtapper_clock::today_local())?;
                }
                if rev < "0009" {
                    migrate::to_0009(&mut conn)?;
                }
                if rev < "0010" {
                    migrate::to_0010(&mut conn)?;
                }
                migrate::to_0011(&mut conn)?;
                Ok(Self { conn })
            }
            // revisions are four digits, so a later one sorts after this one
            Some(later) if later.len() == SCHEMA_REVISION.len() && later > SCHEMA_REVISION => {
                Err(StoreError::Newer(later.to_owned()))
            }
            // only the Python app (its last release, 1.5.0) upgrades an older schema
            Some(older) if older.len() == SCHEMA_REVISION.len() && older < SCHEMA_REVISION => {
                Err(StoreError::Older(older.to_owned()))
            }
            other => Err(StoreError::Incompatible(format!(
                "schema revision {other:?}, this app reads {SCHEMA_REVISION}"
            ))),
        }
    }
}

/// The 0006 schema written into `conn` in one transaction: a failure (or the app stopped) midway leaves no tables,
/// which the next start creates afresh, never a half-made database it would refuse.
fn create_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(&format!("BEGIN;\n{SCHEMA}\nCOMMIT;"))
        .inspect_err(|_| {
            if let Err(e) = conn.execute_batch("ROLLBACK") {
                tracing::warn!(error = %e, "rolling back the half-written schema failed");
            }
        })
}
