/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:35:53.797024
+ Revised: 	2026/12/22 23:35:53.797024
*/

//! Importing a TCG+ event that a hand-made event may already be (item 48): the answer is a question, with the candidates
//! and what a merge would change, and nothing is stored until the person answers. The mapped event waits for the answer
//! (in the importer), so no TCG+ call is repeated when the person chooses.

use timtapper_events::{Event, EventSnapshot, ImportedEvent, StandingRow};
use timtapper_tcg_import::{LinkChange, Mapped, TcgEvent, link_changes, map_event, rank_candidates, standings_of};

use crate::{
    LOG,
    error::ImportError,
    importer::{Imported, Importer},
    queue::Queue,
    save::save,
    shared::Shared,
    token::TokenVault,
};

/// A hand-made event a TCG+ event may be, with what a merge into it would change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeCandidate {
    /// The hand-made event, with its rounds.
    pub event: Event,
    /// The changes a merge makes that the person should see: results that differ, rounds added.
    pub changes: Vec<LinkChange>,
}

/// The question an import asks: "you already added this event by hand, merge them?", the candidates best first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeChoice {
    /// TCG+'s id of the event being imported.
    pub tcg_plus_id: i64,
    /// The name TCG+ gives the event (as mapped).
    pub name: String,
    /// The candidates, best first (never empty).
    pub candidates: Vec<MergeCandidate>,
}

/// What an import answered: the event is stored, or the person is asked first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportAnswer {
    /// Stored (created, or refreshed when TCG+'s id was stored already).
    Stored(Imported),
    /// A hand-made event on the same day may be this one: the person decides (see [`Importer::link`] and
    /// [`Importer::import_new`]).
    Ask(MergeChoice),
}

/// A gathered and mapped event, kept until the person answers (or the next import replaces it).
pub(crate) struct Pending {
    /// TCG+'s id of the event.
    pub(crate) tcg_plus_id: i64,
    /// The mapped event, ready to store.
    pub(crate) mapped: Mapped,
    /// The standings table, as rows.
    pub(crate) rows: Vec<StandingRow>,
    /// The round the table is saved as, when it is a round's table.
    pub(crate) table_round: Option<u32>,
    /// When the gathering began (for the log line).
    pub(crate) started: i64,
}

impl Pending {
    /// The pending event for a gathered and mapped one.
    pub(crate) fn of(tcg_plus_id: i64, gathered: &TcgEvent, mapped: Mapped, started: i64) -> Self {
        Self {
            tcg_plus_id,
            mapped,
            rows: standings_of(&gathered.standings),
            table_round: gathered.swiss_rounds,
            started,
        }
    }

    /// The event as mapped.
    pub(crate) fn event(&self) -> &ImportedEvent {
        &self.mapped.event
    }
}

/// Stores a pending event as an import: created, or merged into the one stored under its TCG+ id.
pub(crate) async fn store_pending<S: Shared>(store: &S, pending: &Pending) -> Result<Imported, ImportError> {
    let saved = store.with(|s| save(s, pending.event(), &pending.rows, pending.table_round))?;
    store.keep().await.map_err(ImportError::Store)?;
    let rounds = pending.event().rounds.len();
    tracing::info!(
        target: LOG,
        id = pending.tcg_plus_id,
        created = saved.created,
        rounds,
        skipped_rounds = pending.mapped.skipped_rounds,
        contradicted_rounds = pending.mapped.contradicted_rounds,
        seconds = timtapper_clock::now_unix() - pending.started,
        "TCG+ event stored"
    );
    Ok(Imported {
        event_id: saved.event_id,
        created: saved.created,
        rounds,
        skipped_rounds: pending.mapped.skipped_rounds,
        contradicted_rounds: pending.mapped.contradicted_rounds,
    })
}

/// Stores the pending event as the link into the hand-made event `event_id` (its values, marks and standings) and keeps
/// the store. Returns the snapshot taken before the link, for an undo.
async fn link_pending<S: Shared>(store: &S, pending: &Pending, event_id: i64) -> Result<EventSnapshot, ImportError> {
    let before = store.with(|s| s.snapshot(event_id))?;
    store.with(|s| -> Result<(), timtapper_events::StoreError> {
        s.link_imported_event(event_id, pending.event())?;
        if let Some(round) = pending.table_round.filter(|round| *round >= 1)
            && !pending.rows.is_empty()
        {
            s.replace_standings(event_id, round, &pending.rows)?;
        }
        Ok(())
    })?;
    store.keep().await.map_err(ImportError::Store)?;
    tracing::info!(target: LOG, id = pending.tcg_plus_id, event_id, "TCG+ event linked to a hand-made one");
    Ok(before)
}

/// The candidates for a pending event: the hand-made events of its day that may be it, best first, each with its
/// changes.
fn choice_of(pending: &Pending, ranked: Vec<Event>) -> MergeChoice {
    let candidates = ranked
        .into_iter()
        .map(|event| {
            let changes = link_changes(&event, pending.event());
            MergeCandidate { event, changes }
        })
        .collect();
    MergeChoice {
        tcg_plus_id: pending.tcg_plus_id,
        name: pending.event().name.clone(),
        candidates,
    }
}

impl<V: TokenVault, Q: Queue> Importer<V, Q> {
    /// Gathers and maps one TCG+ event (renewing the sign-in once when it has expired), keeping it as pending.
    pub(crate) async fn gather_pending(&mut self, id: i64) -> Result<Pending, ImportError> {
        let started = timtapper_clock::now_unix();
        let gathered = self.gather_refreshing(id).await?;
        let mapped = map_event(&gathered, &*self.known_leader, &*self.set_on_day)?;
        Ok(Pending::of(id, &gathered, mapped, started))
    }

    /// Takes the pending event for `tcg_plus_id` (the one the question was asked about), or gathers it again when none
    /// is kept for it.
    async fn pending_for(&mut self, tcg_plus_id: i64) -> Result<Pending, ImportError> {
        match self.pending.take() {
            Some(pending) if pending.tcg_plus_id == tcg_plus_id => Ok(pending),
            _ => self.gather_pending(tcg_plus_id).await,
        }
    }

    /// Imports TCG+ event `id` unless a hand-made event of its day may be it: then the answer is the question, and the
    /// event waits (nothing is stored). An event already stored under its TCG+ id is refreshed, never asked about.
    ///
    /// # Errors
    /// [`ImportError`] as for [`Importer::import_one`].
    pub async fn import_asking<S: Shared>(&mut self, store: &S, id: i64) -> Result<ImportAnswer, ImportError> {
        let pending = self.gather_pending(id).await?;
        if store.with(|s| s.event_by_tcg_plus_id(id))?.is_none() {
            let same_day = store.with(|s| s.candidates_for(&pending.event().date))?;
            let ranked = rank_candidates(pending.event(), &same_day);
            if !ranked.is_empty() {
                let choice = choice_of(&pending, ranked);
                self.pending = Some(pending);
                return Ok(ImportAnswer::Ask(choice));
            }
        }
        store_pending(store, &pending).await.map(ImportAnswer::Stored)
    }

    /// Links TCG+ event `tcg_plus_id` into the hand-made event `event_id` (the person's merge). Returns the snapshot
    /// taken before the link: the undo.
    ///
    /// # Errors
    /// [`ImportError`]: TCG+ refused the gathering, or the store refused the link.
    pub async fn link<S: Shared>(
        &mut self,
        store: &S,
        tcg_plus_id: i64,
        event_id: i64,
    ) -> Result<EventSnapshot, ImportError> {
        let pending = self.pending_for(tcg_plus_id).await?;
        link_pending(store, &pending, event_id).await
    }

    /// Imports TCG+ event `tcg_plus_id` as a new event, although a hand-made one may be it ("Keep both").
    ///
    /// # Errors
    /// [`ImportError`] as for [`Importer::import_one`].
    pub async fn import_new<S: Shared>(&mut self, store: &S, tcg_plus_id: i64) -> Result<Imported, ImportError> {
        let pending = self.pending_for(tcg_plus_id).await?;
        store_pending(store, &pending).await
    }
}
