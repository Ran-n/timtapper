/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.870429
+ Revised: 	2026/12/23 02:48:29.983476
*/

//! What the app asks of the storage that keeps its events. The platform layer implements it with `SQLite`.

use std::collections::BTreeMap;

use crate::{
    Event, EventChange, EventSnapshot, EventType, GameChange, ImportedEvent, LeaderRef, NameCount, NewEvent, NewRound,
    Refusal, Round, RoundAt, RoundChange, StandingRow,
};

/// Why the storage could not answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// The database file is not one this app can open (another app's file, or an older schema).
    #[error("not a timtapper database: {0}")]
    Incompatible(String),
    /// The database was written by a newer version of the app (a later schema revision): only an update opens it.
    #[error("the database is from a newer version (schema revision {0})")]
    Newer(String),
    /// The database is from the Python app's time (an older schema revision): the Python app upgrades it, once.
    #[error(
        "the database is from an older version (schema revision {0}): open it once in the Python app first, so it is \
         upgraded, then open it here"
    )]
    Older(String),
    /// The database refused a read or a write.
    #[error("database error: {0}")]
    Database(String),
    /// Another tab of the browser saved the database after this one loaded it, so this tab stopped saving: its later
    /// changes are kept in memory only, until the page is reloaded.
    #[error("another tab saved the database after this one loaded it: reload this tab to see its changes")]
    Stale,
    /// The change breaks a rule, or names something that doesn't exist; nothing was changed.
    #[error(transparent)]
    Refused(#[from] Refusal),
}

/// The events of one install.
pub trait EventStore {
    /// Every event with its rounds and games, newest first (by date, then the latest added).
    ///
    /// # Errors
    /// [`StoreError::Database`] when the database can't be read.
    fn events(&self) -> Result<Vec<Event>, StoreError>;

    /// One event with its rounds and games.
    ///
    /// # Errors
    /// [`Refusal::EventNotFound`], or [`StoreError::Database`].
    fn event(&self, id: i64) -> Result<Event, StoreError>;

    /// Adds an event; returns it.
    ///
    /// # Errors
    /// A [`Refusal`] for a blank or too long name, an invalid date or an unknown leader; or
    /// [`StoreError::Database`]. Nothing is changed on an error, here and in every write below.
    fn create_event(&mut self, new: &NewEvent) -> Result<Event, StoreError>;

    /// Changes an event's own fields; returns it.
    ///
    /// # Errors
    /// A [`Refusal`] as for [`EventStore::create_event`], or for counts out of range, a placement past the
    /// players, an unknown set or a missing event.
    fn update_event(&mut self, id: i64, change: &EventChange) -> Result<Event, StoreError>;

    /// Fills the set of a TCG+ event that has none, as the set its day falls in (the backfill). It is not the person's
    /// change, so no mark is left, and a set the person set or cleared is never filled. Returns whether it was filled:
    /// false for a missing event, one not from TCG+, one with a set or a mark on its set, or a code the catalogue has
    /// no set for.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the write fails.
    fn fill_set_code(&mut self, id: i64, code: &str) -> Result<bool, StoreError>;

    /// Finishes every event dated before `today` (`YYYY-MM-DD`, the local day) that is still in progress and that the
    /// person hasn't finished or reopened by hand. Returns how many. Not a user edit: the day rule, not the person.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the write is refused; nothing is changed.
    fn finish_past_events(&mut self, today: &str) -> Result<usize, StoreError>;

    /// Deletes an event with its rounds and games.
    ///
    /// # Errors
    /// [`Refusal::EventNotFound`], or [`StoreError::Database`].
    fn delete_event(&mut self, id: i64) -> Result<(), StoreError>;

    /// Adds a last round with its empty games; returns it.
    ///
    /// # Errors
    /// A [`Refusal`] from [`crate::plan_new_round`], for an unknown opponent or a missing event.
    fn add_round(&mut self, event_id: i64, new: &NewRound) -> Result<Round, StoreError>;

    /// Changes a round (see [`crate::plan_round_change`]); returns it.
    ///
    /// # Errors
    /// A [`Refusal`] from the plan, for an unknown opponent or a missing round.
    fn update_round(&mut self, at: RoundAt, change: &RoundChange) -> Result<Round, StoreError>;

    /// Changes one game; returns its whole round, whose result may have changed.
    ///
    /// # Errors
    /// A [`Refusal`] from [`crate::check_game`], or for a missing round.
    fn update_game(&mut self, at: RoundAt, game_no: u8, change: &GameChange) -> Result<Round, StoreError>;

    /// Deletes a round and renumbers the later ones, so rounds stay 1 to n.
    ///
    /// # Errors
    /// A [`Refusal`] for a missing round, or [`StoreError::Database`].
    fn delete_round(&mut self, at: RoundAt) -> Result<(), StoreError>;

    /// The names of every event of a type but `except`: what a suggested name is numbered after.
    ///
    /// # Errors
    /// [`StoreError::Database`].
    fn names_of_type(&self, event_type: EventType, except: Option<i64>) -> Result<Vec<String>, StoreError>;

    /// Every spelling of an opponent's name that a round (no byes) holds, with the member number it comes with and how many
    /// rounds hold it: what the round editor's suggestions are made from.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the read fails.
    fn opponent_names(&self) -> Result<Vec<NameCount>, StoreError>;

    /// The stores events were held at, the most used first (ties by name), for the suggestions while one is typed.
    ///
    /// # Errors
    /// [`StoreError::Database`] when the read fails.
    fn stores_used(&self) -> Result<Vec<String>, StoreError>;

    /// Your leader in the latest event that notes one: the default for a new event.
    ///
    /// # Errors
    /// [`StoreError::Database`].
    fn last_used_leader(&self) -> Result<Option<LeaderRef>, StoreError>;

    /// The event gathered from TCG+ with this id, if one is stored (the importer's dedup lookup).
    ///
    /// # Errors
    /// [`StoreError::Database`].
    fn event_by_tcg_plus_id(&self, tcg_plus_event_id: i64) -> Result<Option<Event>, StoreError>;

    /// Stores an event gathered from TCG+ with all its rounds, in one transaction; returns it.
    ///
    /// # Errors
    /// [`Refusal::AlreadyImported`] when that TCG+ id is stored (merge instead); a [`Refusal`] for an invalid name,
    /// date, leader or set, a bye with an opponent, a game past the best of, or more rounds than [`crate::ROUNDS_MAX`];
    /// or [`StoreError::Database`].
    fn create_imported_event(&mut self, new: &ImportedEvent) -> Result<Event, StoreError>;

    /// Merges a refresh from TCG+ into event `id` (found by its TCG+ id): each event field and each round field the
    /// person hasn't changed (`user_set`) takes the refreshed value, rounds the event lacks are added, and its refresh
    /// time is set. Nothing the person changed is written, and a merge makes no marks. Returns the event.
    ///
    /// # Errors
    /// [`Refusal::NotFromTcgPlus`] for a manual event, [`Refusal::EventNotFound`], or the refusals of
    /// [`EventStore::create_imported_event`] for the values written.
    fn merge_imported_event(&mut self, id: i64, incoming: &ImportedEvent) -> Result<Event, StoreError>;

    /// The hand-made events (no TCG+ id) dated `date` (`YYYY-MM-DD`): the ones a TCG+ event of that day may be.
    ///
    /// # Errors
    /// [`StoreError::Database`].
    fn candidates_for(&self, date: &str) -> Result<Vec<Event>, StoreError>;

    /// Links the hand-made event `id` to the TCG+ event `incoming` (item 48's merge): the event takes TCG+'s id and
    /// source, the fields and round parts the person filled stay theirs (marked), TCG+'s values fill the rest, a
    /// hand-made round takes TCG+'s table, names and results (where it has none, or where TCG+'s differ), and TCG+'s
    /// rounds it lacks are added. Its hand-made rounds TCG+ doesn't have stay. One transaction. Returns the event.
    ///
    /// # Errors
    /// [`Refusal::EventNotFound`]; [`Refusal::AlreadyImported`] when the event is from TCG+ already or `incoming`'s id is
    /// stored under another event; the refusals of [`EventStore::create_imported_event`] for the values written.
    fn link_imported_event(&mut self, id: i64, incoming: &ImportedEvent) -> Result<Event, StoreError>;

    /// Merges the TCG+ event `imported_id` into the hand-made event `manual_id` (item 49): the imported copy's values
    /// are linked into the hand-made event as [`EventStore::link_imported_event`] does, its standings move over where
    /// the hand-made event has none, and the copy is deleted. One transaction. Returns the hand-made event.
    ///
    /// # Errors
    /// [`Refusal::EventNotFound`]; [`Refusal::NotFromTcgPlus`] when `imported_id` is not from TCG+; the refusals of
    /// [`EventStore::link_imported_event`].
    fn merge_into_manual(&mut self, imported_id: i64, manual_id: i64) -> Result<Event, StoreError>;

    /// Everything event `id` holds as it stands now (for an undo).
    ///
    /// # Errors
    /// [`Refusal::EventNotFound`], or [`StoreError::Database`].
    fn snapshot(&self, id: i64) -> Result<EventSnapshot, StoreError>;

    /// Puts the snapshots back as they were, each event under its own id: every event named is replaced (deleted, then
    /// written again with its rounds, games, marks and standings). One transaction.
    ///
    /// # Errors
    /// [`StoreError::Database`] when a write fails; nothing is changed then.
    fn restore(&mut self, snapshots: &[EventSnapshot]) -> Result<(), StoreError>;

    /// Replaces the standings saved for round `round_no` of event `event_id` with `rows`.
    ///
    /// # Errors
    /// [`Refusal::EventNotFound`] for a missing event, or [`StoreError::Database`] (a row the rules refuse, e.g. a
    /// rank of 0).
    fn replace_standings(&mut self, event_id: i64, round_no: u32, rows: &[StandingRow]) -> Result<(), StoreError>;

    /// The standings saved for round `round_no` of event `event_id`, in the order TCG+ listed them; empty when none
    /// were saved.
    ///
    /// # Errors
    /// [`StoreError::Database`].
    fn standings(&self, event_id: i64, round_no: u32) -> Result<Vec<StandingRow>, StoreError>;

    /// Every saved standings row of every event, as `(round number, row)` lists by event id: what a backup holds.
    ///
    /// # Errors
    /// [`StoreError::Database`].
    fn all_standings(&self) -> Result<BTreeMap<i64, Vec<(u32, StandingRow)>>, StoreError>;
}
