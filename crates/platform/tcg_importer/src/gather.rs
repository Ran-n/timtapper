/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:07:09.527787
+ Revised: 	2026/12/23 03:08:16.045501
*/

//! What TCG+ answers about one event, as the mapping reads it. Each call is paced by the client; an answer TCG+ won't
//! give (the player didn't play it) leaves that part out, and the rest is still imported.

use timtapper_tcg_import::{Outcome, TcgEvent};
use timtapper_tcg_plus::{EventDetail, HistoryRound, Standings, TcgPlus, TcgPlusError};

use crate::{
    LOG,
    adapt::{round_of, row_of, rules_of},
    error::tcg_kind,
};

/// The answer as `Some`, or `None` when TCG+ says the player didn't play the event; any other error passes on.
fn or_none<T>(answer: Result<T, TcgPlusError>) -> Result<Option<T>, TcgPlusError> {
    match answer {
        Ok(value) => Ok(Some(value)),
        Err(TcgPlusError::NotPlayed) => Ok(None),
        Err(error) => Err(error),
    }
}

/// An optional part of the answers (the final results, the deck): a refusal of it leaves the part out, logged by its
/// kind, so the rounds and the table still import. A block, an expired sign-in and no network stop the import all the
/// same, as does any other failure of a call that is needed.
fn optional<T>(part: &'static str, answer: Result<T, TcgPlusError>) -> Result<Option<T>, TcgPlusError> {
    match answer {
        Err(error @ (TcgPlusError::Blocked | TcgPlusError::SignedOut | TcgPlusError::Network(_))) => Err(error),
        Err(TcgPlusError::NotPlayed) => Ok(None),
        Err(error) => {
            tracing::warn!(target: LOG, part, kind = tcg_kind(&error), "TCG+ part left out");
            Ok(None)
        }
        Ok(value) => Ok(Some(value)),
    }
}

/// Whether the event's final results are out (a refusal of them reads as not out yet).
async fn finished(tcg: &TcgPlus, id: i64) -> Result<bool, TcgPlusError> {
    let placings = optional("results", tcg.event_result(id).await)?;
    Ok(placings.is_some_and(|p| !p.is_empty()))
}

/// The leader card of the player's registered deck, when the event has one and the recipe gives a leader (a refusal
/// of either reads as no leader).
async fn leader_of(tcg: &TcgPlus, id: i64) -> Result<Option<String>, TcgPlusError> {
    match optional("deck", tcg.registered_deck(id).await)?.flatten() {
        Some(deck) => Ok(optional("leader", tcg.deck_leader(&deck.url_code).await)?.flatten()),
        None => Ok(None),
    }
}

/// The event's fields from its details.
fn event_of(id: i64, refreshed_at: String, detail: &EventDetail, outcome: Outcome) -> TcgEvent {
    TcgEvent {
        id,
        refreshed_at,
        series_title: detail.event_series_title.clone(),
        organizer: detail.organizer_name.clone(),
        place: detail
            .event_place_geo
            .map(|p| timtapper_events::Place { lat: p.lat, lng: p.lng }),
        start: detail.start_datetime.clone(),
        applicants: detail.count_applicants,
        games: None,
        stages: timtapper_tcg_import::Stages::SwissThenCut,
        swiss_rounds: None,
        outcome,
        rounds: Vec::new(),
        standings: Vec::new(),
        leader: None,
    }
}

/// Adds the standings' rules, Swiss round count and rows to the event.
fn with_standings(mut event: TcgEvent, standings: Option<&Standings>) -> TcgEvent {
    if let Some(standings) = standings {
        let (games, stages) = rules_of(standings.rules);
        event.games = Some(games);
        event.stages = stages;
        event.swiss_rounds = standings.round_no;
        event.standings = standings.rows.iter().map(row_of).collect();
    }
    event
}

/// Adds the player's rounds and the leader to the event.
fn with_rounds(mut event: TcgEvent, history: &[HistoryRound], leader: Option<String>) -> TcgEvent {
    event.rounds = history.iter().map(round_of).collect();
    event.leader = leader;
    event
}

/// Gathers event `id` from TCG+: its details (required), then its rounds, standings, final results and the registered
/// deck's leader (each left out when TCG+ says the player didn't play the event). `refreshed_at` is the stamp the
/// answers are kept under, `YYYY-MM-DD HH:MM:SS` (UTC).
///
/// # Errors
/// Any [`TcgPlusError`] but `NotPlayed` for the parts above: a `NotPlayed` on the details means the player didn't play
/// the event, and the import of it is refused.
pub async fn gather(tcg: &TcgPlus, id: i64, refreshed_at: String) -> Result<TcgEvent, TcgPlusError> {
    let detail = tcg.event(id).await?;
    let history = or_none(tcg.history(id).await)?.unwrap_or_default();
    let standings = or_none(tcg.standings(id).await)?;
    let outcome = if finished(tcg, id).await? {
        Outcome::Finished
    } else {
        Outcome::Running
    };
    let leader = leader_of(tcg, id).await?;
    let event = event_of(id, refreshed_at, &detail, outcome);
    Ok(with_rounds(with_standings(event, standings.as_ref()), &history, leader))
}
