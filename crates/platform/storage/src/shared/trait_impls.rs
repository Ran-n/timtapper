/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:41.638563
+ Revised: 	2026/12/23 02:48:30.168506
*/

//! The events and the leader catalogue of the shared database, as the model's traits ask for them. Each call borrows the
//! store only for itself (see `SharedStore`), and a write first asks the test probes whether it must fail.

use std::collections::BTreeMap;

use timtapper_catalog::{Leader, LeaderRecord, LeaderStore, Upserted};
use timtapper_events::{
    Event, EventChange, EventSnapshot, EventStore, EventType, GameChange, ImportedEvent, LeaderRef, NameCount,
    NewEvent, NewRound, Round, RoundAt, RoundChange, StandingRow, StoreError,
};

use super::SharedStore;
use crate::Write;

impl EventStore for SharedStore {
    fn events(&self) -> Result<Vec<Event>, StoreError> {
        self.store.borrow().events()
    }

    fn event(&self, id: i64) -> Result<Event, StoreError> {
        self.store.borrow().event(id)
    }

    fn create_event(&mut self, new: &NewEvent) -> Result<Event, StoreError> {
        self.check(Write::CreateEvent)?;
        self.store.borrow_mut().create_event(new)
    }

    fn fill_set_code(&mut self, id: i64, code: &str) -> Result<bool, StoreError> {
        self.check(Write::UpdateEvent)?;
        self.store.borrow_mut().fill_set_code(id, code)
    }

    fn update_event(&mut self, id: i64, change: &EventChange) -> Result<Event, StoreError> {
        self.check(Write::UpdateEvent)?;
        self.store.borrow_mut().update_event(id, change)
    }

    fn stores_used(&self) -> Result<Vec<String>, StoreError> {
        self.store.borrow().stores_used()
    }

    fn finish_past_events(&mut self, today: &str) -> Result<usize, StoreError> {
        self.check(Write::FinishPastEvents)?;
        self.store.borrow_mut().finish_past_events(today)
    }

    fn delete_event(&mut self, id: i64) -> Result<(), StoreError> {
        self.check(Write::DeleteEvent)?;
        self.store.borrow_mut().delete_event(id)
    }

    fn add_round(&mut self, event_id: i64, new: &NewRound) -> Result<Round, StoreError> {
        self.check(Write::AddRound)?;
        self.store.borrow_mut().add_round(event_id, new)
    }

    fn update_round(&mut self, at: RoundAt, change: &RoundChange) -> Result<Round, StoreError> {
        self.check(Write::UpdateRound)?;
        self.store.borrow_mut().update_round(at, change)
    }

    fn update_game(&mut self, at: RoundAt, game_no: u8, change: &GameChange) -> Result<Round, StoreError> {
        self.check(Write::UpdateGame)?;
        self.store.borrow_mut().update_game(at, game_no, change)
    }

    fn delete_round(&mut self, at: RoundAt) -> Result<(), StoreError> {
        self.check(Write::DeleteRound)?;
        self.store.borrow_mut().delete_round(at)
    }

    fn names_of_type(&self, event_type: EventType, except: Option<i64>) -> Result<Vec<String>, StoreError> {
        self.store.borrow().names_of_type(event_type, except)
    }

    fn opponent_names(&self) -> Result<Vec<NameCount>, StoreError> {
        self.store.borrow().opponent_names()
    }

    fn last_used_leader(&self) -> Result<Option<LeaderRef>, StoreError> {
        self.store.borrow().last_used_leader()
    }

    fn event_by_tcg_plus_id(&self, tcg_plus_event_id: i64) -> Result<Option<Event>, StoreError> {
        self.store.borrow().event_by_tcg_plus_id(tcg_plus_event_id)
    }

    fn create_imported_event(&mut self, new: &ImportedEvent) -> Result<Event, StoreError> {
        self.check(Write::ImportEvent)?;
        self.store.borrow_mut().create_imported_event(new)
    }

    fn merge_imported_event(&mut self, id: i64, incoming: &ImportedEvent) -> Result<Event, StoreError> {
        self.check(Write::ImportEvent)?;
        self.store.borrow_mut().merge_imported_event(id, incoming)
    }

    fn candidates_for(&self, date: &str) -> Result<Vec<Event>, StoreError> {
        self.store.borrow().candidates_for(date)
    }

    fn link_imported_event(&mut self, id: i64, incoming: &ImportedEvent) -> Result<Event, StoreError> {
        self.check(Write::ImportEvent)?;
        self.store.borrow_mut().link_imported_event(id, incoming)
    }

    fn merge_into_manual(&mut self, imported_id: i64, manual_id: i64) -> Result<Event, StoreError> {
        self.check(Write::ImportEvent)?;
        self.store.borrow_mut().merge_into_manual(imported_id, manual_id)
    }

    fn snapshot(&self, id: i64) -> Result<EventSnapshot, StoreError> {
        self.store.borrow().snapshot(id)
    }

    fn restore(&mut self, snapshots: &[EventSnapshot]) -> Result<(), StoreError> {
        self.check(Write::ImportEvent)?;
        self.store.borrow_mut().restore(snapshots)
    }

    fn replace_standings(&mut self, event_id: i64, round_no: u32, rows: &[StandingRow]) -> Result<(), StoreError> {
        self.check(Write::Standings)?;
        self.store.borrow_mut().replace_standings(event_id, round_no, rows)
    }

    fn standings(&self, event_id: i64, round_no: u32) -> Result<Vec<StandingRow>, StoreError> {
        self.store.borrow().standings(event_id, round_no)
    }

    fn all_standings(&self) -> Result<BTreeMap<i64, Vec<(u32, StandingRow)>>, StoreError> {
        self.store.borrow().all_standings()
    }
}

impl LeaderStore for SharedStore {
    type Error = StoreError;

    fn upsert_leaders(&mut self, records: &[LeaderRecord]) -> Result<Upserted, StoreError> {
        self.check(Write::Leaders)?;
        self.store.borrow_mut().upsert_leaders(records)
    }

    fn set_releases(&mut self, releases: &BTreeMap<String, String>) -> Result<usize, StoreError> {
        self.store.borrow_mut().set_releases(releases)
    }

    fn release_dates(&self) -> Result<BTreeMap<String, String>, StoreError> {
        self.store.borrow().release_dates()
    }

    fn leaders(&self) -> Result<Vec<Leader>, StoreError> {
        #[cfg(feature = "test-probes")]
        self.leader_reads.note();
        self.store.borrow().leaders()
    }
}
