/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.038173
+ Revised: 	2026/12/23 02:48:30.090150
*/

//! The events model's [`EventStore`] on SQLite. Every write runs in one transaction: a refused or failed change
//! leaves the database as it was.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use timtapper_events::{
    Event, EventChange, EventSnapshot, EventStore, EventType, GameChange, ImportedEvent, LeaderRef, NameCount,
    NewEvent, NewRound, Refusal, Round, RoundAt, RoundChange, StandingRow, StoreError,
};

use crate::store::db_error;
use crate::{SqliteStore, read, snapshot, standings, write_event, write_imported, write_link, write_round};

impl SqliteStore {
    /// Runs `write` in a transaction, committed only when it succeeds.
    pub(crate) fn in_transaction<T>(
        &mut self,
        write: impl FnOnce(&Transaction) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let tx = self.conn.transaction().map_err(|e| db_error(&e))?;
        let out = write(&tx)?;
        tx.commit().map_err(|e| db_error(&e))?;
        Ok(out)
    }
}

fn load_event(conn: &Connection, id: i64) -> Result<Event, StoreError> {
    read::event(conn, id)
        .map_err(|e| db_error(&e))?
        .ok_or_else(|| Refusal::EventNotFound(id).into())
}

fn load_round(conn: &Connection, at: RoundAt) -> Result<Round, StoreError> {
    load_event(conn, at.event_id)?
        .rounds
        .into_iter()
        .find(|r| r.round_no == at.round_no)
        .ok_or_else(|| {
            Refusal::RoundNotFound {
                event_id: at.event_id,
                round_no: at.round_no,
            }
            .into()
        })
}

impl EventStore for SqliteStore {
    fn events(&self) -> Result<Vec<Event>, StoreError> {
        read::events(&self.conn).map_err(|e| db_error(&e))
    }

    fn event(&self, id: i64) -> Result<Event, StoreError> {
        load_event(&self.conn, id)
    }

    fn create_event(&mut self, new: &NewEvent) -> Result<Event, StoreError> {
        self.in_transaction(|tx| {
            let id = write_event::create(tx, new)?;
            load_event(tx, id)
        })
    }

    fn fill_set_code(&mut self, id: i64, code: &str) -> Result<bool, StoreError> {
        crate::fill_set::fill(&self.conn, id, code)
    }

    fn update_event(&mut self, id: i64, change: &EventChange) -> Result<Event, StoreError> {
        self.in_transaction(|tx| {
            let now = load_event(tx, id)?;
            write_event::update(tx, &now, change)?;
            load_event(tx, id)
        })
    }

    fn delete_event(&mut self, id: i64) -> Result<(), StoreError> {
        self.in_transaction(|tx| write_event::delete(tx, id))
    }

    fn stores_used(&self) -> Result<Vec<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT store FROM event WHERE store <> '' GROUP BY store ORDER BY count(*) DESC, store LIMIT 20")
            .map_err(|e| db_error(&e))?;
        let rows = stmt.query_map([], |r| r.get(0)).map_err(|e| db_error(&e))?;
        rows.collect::<Result<_, _>>().map_err(|e| db_error(&e))
    }

    fn finish_past_events(&mut self, today: &str) -> Result<usize, StoreError> {
        let finished = self.in_transaction(|tx| {
            tx.execute(
                "UPDATE event SET finished = 1 WHERE finished = 0 AND date < ?1 AND tcg_plus_event_id IS NULL
                 AND NOT EXISTS (SELECT 1 FROM user_edit u
                    WHERE u.entity = 'event' AND u.entity_id = event.id AND u.field = 'finished')",
                [today],
            )
            .map_err(|e| db_error(&e))
        })?;
        tracing::info!(finished, "past events finished by the day rule");
        Ok(finished)
    }

    fn add_round(&mut self, event_id: i64, new: &NewRound) -> Result<Round, StoreError> {
        self.in_transaction(|tx| {
            let round_no = write_round::add(tx, event_id, new)?;
            load_round(tx, RoundAt { event_id, round_no })
        })
    }

    fn update_round(&mut self, at: RoundAt, change: &RoundChange) -> Result<Round, StoreError> {
        self.in_transaction(|tx| {
            let now = load_round(tx, at)?;
            write_round::update(tx, (at, &now), change)?;
            load_round(tx, at)
        })
    }

    fn update_game(&mut self, at: RoundAt, game_no: u8, change: &GameChange) -> Result<Round, StoreError> {
        self.in_transaction(|tx| {
            let now = load_round(tx, at)?;
            write_round::update_game(tx, (at, &now), game_no, *change)?;
            load_round(tx, at)
        })
    }

    fn delete_round(&mut self, at: RoundAt) -> Result<(), StoreError> {
        self.in_transaction(|tx| write_round::delete(tx, at))
    }

    fn names_of_type(&self, event_type: EventType, except: Option<i64>) -> Result<Vec<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT e.name FROM event e JOIN event_type t ON t.id = e.event_type_id
                 WHERE t.\"key\" = ?1 AND (?2 IS NULL OR e.id != ?2)",
            )
            .map_err(|e| db_error(&e))?;
        let names = stmt
            .query_map(params![event_type.key(), except], |r| r.get(0))
            .map_err(|e| db_error(&e))?;
        names.collect::<Result<_, _>>().map_err(|e| db_error(&e))
    }

    fn opponent_names(&self) -> Result<Vec<NameCount>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT opponent_name, opponent_member, count(*) FROM \"match\"
                 WHERE kind <> 'bye' AND trim(opponent_name) <> ''
                 GROUP BY opponent_name, opponent_member ORDER BY count(*) DESC, opponent_name",
            )
            .map_err(|e| db_error(&e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(NameCount {
                    name: r.get(0)?,
                    member: r.get(1)?,
                    count: r.get(2)?,
                })
            })
            .map_err(|e| db_error(&e))?;
        rows.collect::<Result<_, _>>().map_err(|e| db_error(&e))
    }

    fn last_used_leader(&self) -> Result<Option<LeaderRef>, StoreError> {
        self.conn
            .query_row(
                "SELECT l.code, l.name FROM event e JOIN leader l ON l.id = e.leader_id
                 ORDER BY e.date DESC, e.id DESC LIMIT 1",
                [],
                |r| {
                    Ok(LeaderRef {
                        code: r.get(0)?,
                        name: r.get(1)?,
                    })
                },
            )
            .optional()
            .map_err(|e| db_error(&e))
    }

    fn event_by_tcg_plus_id(&self, tcg_plus_event_id: i64) -> Result<Option<Event>, StoreError> {
        match write_imported::stored_id(&self.conn, tcg_plus_event_id)? {
            Some(id) => read::event(&self.conn, id).map_err(|e| db_error(&e)),
            None => Ok(None),
        }
    }

    fn create_imported_event(&mut self, new: &ImportedEvent) -> Result<Event, StoreError> {
        self.in_transaction(|tx| {
            let id = write_imported::create(tx, new)?;
            load_event(tx, id)
        })
    }

    fn merge_imported_event(&mut self, id: i64, incoming: &ImportedEvent) -> Result<Event, StoreError> {
        self.in_transaction(|tx| {
            write_imported::merge(tx, id, incoming)?;
            load_event(tx, id)
        })
    }

    fn candidates_for(&self, date: &str) -> Result<Vec<Event>, StoreError> {
        write_link::candidates(&self.conn, date)
    }

    fn link_imported_event(&mut self, id: i64, incoming: &ImportedEvent) -> Result<Event, StoreError> {
        self.in_transaction(|tx| {
            write_link::link(tx, id, incoming, &BTreeSet::new())?;
            load_event(tx, id)
        })
    }

    fn merge_into_manual(&mut self, imported_id: i64, manual_id: i64) -> Result<Event, StoreError> {
        self.in_transaction(|tx| {
            write_link::merge_into_manual(tx, imported_id, manual_id)?;
            load_event(tx, manual_id)
        })
    }

    fn snapshot(&self, id: i64) -> Result<EventSnapshot, StoreError> {
        snapshot::take(&self.conn, id)
    }

    fn restore(&mut self, snapshots: &[EventSnapshot]) -> Result<(), StoreError> {
        self.in_transaction(|tx| snapshot::restore(tx, snapshots))
    }

    fn replace_standings(&mut self, event_id: i64, round_no: u32, rows: &[StandingRow]) -> Result<(), StoreError> {
        self.in_transaction(|tx| standings::replace(tx, event_id, round_no, rows))
    }

    fn standings(&self, event_id: i64, round_no: u32) -> Result<Vec<StandingRow>, StoreError> {
        standings::read(&self.conn, event_id, round_no)
    }

    fn all_standings(&self) -> Result<BTreeMap<i64, Vec<(u32, StandingRow)>>, StoreError> {
        standings::read_all(&self.conn)
    }
}
