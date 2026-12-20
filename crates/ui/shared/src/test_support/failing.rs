/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:24:01.032074
+ Revised: 	2026/12/20 02:24:01.032074
*/

//! Event reads that really fail, for the UI crates' tests: the database is a file in a folder of its own, so a second
//! connection can break it. Renaming the event table away makes every read of an event fail with SQLite's own words, as
//! a damaged file does; holding the file locked makes the reads fail with "database is locked". Both go through the
//! store the screen reads, so the failure is the store's, not a stand-in's.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use timtapper_events::{EventStore, EventType, NewEvent};
use timtapper_storage::{SharedStore, SqliteStore};
use tracing_subscriber::fmt::MakeWriter;

use super::Setup;

/// A database file with one locals event, for the tests to break, lock and mend.
pub struct Unreadable {
    /// The setup a harness renders with: its database is the file.
    pub setup: Setup,
    /// The event's id.
    pub id: i64,
    path: PathBuf,
    _folder: tempfile::TempDir,
}

impl Default for Unreadable {
    fn default() -> Self {
        Self::new()
    }
}

impl Unreadable {
    /// A new database file with one event, readable.
    ///
    /// # Panics
    /// When the folder, the database or the event can't be made.
    #[must_use]
    pub fn new() -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("timtapper.db");
        let mut shared = SharedStore::new(SqliteStore::open_or_create(&path).expect("a database"));
        let event = shared
            .create_event(&NewEvent {
                name: "Locals".into(),
                event_type: EventType::from_key("locals").expect("a type"),
                date: "2026-10-05".into(),
                leader: None,
            })
            .expect("created");
        let mut setup = Setup::new();
        setup.store = shared;
        Self {
            setup,
            id: event.id,
            path,
            _folder: folder,
        }
    }

    /// Breaks the event reads: the event table is renamed away, so each read fails with "no such table".
    pub fn break_reads(&self) {
        rename(&self.path, "event", "event_gone");
    }

    /// Mends them: the table is renamed back.
    pub fn mend_reads(&self) {
        rename(&self.path, "event_gone", "event");
    }

    /// Breaks the event rows' reads another way: the name column is renamed away, so each read fails with "no such
    /// column" (a different error from a missing table).
    ///
    /// # Panics
    /// When SQLite refuses the change.
    pub fn break_name_column(&self) {
        let conn = Connection::open(&self.path).expect("a second connection");
        conn.execute_batch("ALTER TABLE event RENAME COLUMN name TO name_gone")
            .expect("renamed");
    }

    /// Breaks the leader catalogue reads: its colour table is renamed away (the event reads do not use it).
    pub fn break_leaders(&self) {
        rename(&self.path, "leader_color", "leader_color_gone");
    }
}

/// Renames table `from` to `to` through a second connection.
fn rename(path: &Path, from: &str, to: &str) {
    let conn = Connection::open(path).expect("a second connection");
    conn.execute_batch(&format!("ALTER TABLE {from} RENAME TO {to}"))
        .expect("renamed");
}

/// Log lines a test's `logged` run wrote.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("readable").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl MakeWriter<'_> for Captured {
    type Writer = Self;

    fn make_writer(&self) -> Self::Writer {
        self.clone()
    }
}

/// What `act` logged, as text (every level the app logs at, from error up).
///
/// # Panics
/// When the log lock is poisoned, which only a panic inside `act` causes.
pub fn logged(act: impl FnOnce()) -> String {
    let captured = Captured::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(captured.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, act);
    let bytes = captured.0.lock().expect("readable").clone();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Draws a screen again after a write elsewhere (the store's revision moves, as after any write), and returns its page.
/// `services` is the screen's own, taken while it rendered.
pub fn redraw_after_write(dom: &mut dioxus::prelude::VirtualDom, services: &crate::Services) -> String {
    dom.in_scope(dioxus::prelude::ScopeId::ROOT, || {
        let _ = services.write(|_| Ok::<(), timtapper_events::StoreError>(()));
    });
    dom.process_events();
    let _ = dom.render_immediate_to_vec();
    dioxus_ssr::render(dom)
}
