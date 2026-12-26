/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:11.978633
+ Revised: 	2026/12/26 02:25:14.437891
*/

//! The event: its name, type, date, store, players, placement, whether the player dropped, and the leader, mapped
//! from what TCG+ answered. Its rounds come from `rounds`, its standings from `standings`.

use timtapper_events::{EVENT_NAME_MAX, ImportedEvent, STORE_MAX, is_count, is_iso_date};

use crate::{
    input::{Outcome, Stages, TcgEvent},
    rounds::rounds_of,
    short_name::short_name,
    title::event_type_of,
};

/// Why an event can't be mapped.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MapError {
    /// TCG+ gave no start date (or not a date), so the event has no day.
    #[error("TCG+ gave the event no start date")]
    NoDate,
}

/// The event mapped, with what the mapping had to skip or could not reconcile.
pub struct Mapped {
    /// The event, ready to store.
    pub event: ImportedEvent,
    /// Rounds skipped for having no usable number.
    pub skipped_rounds: u32,
    /// Rounds whose counts contradict TCG+'s result (TCG+'s result is kept).
    pub contradicted_rounds: u32,
}

/// The event's name: its series title, else its store, else a name with its TCG+ id; at most `EVENT_NAME_MAX`
/// characters.
fn name_of(input: &TcgEvent) -> String {
    let name = short_name(input.series_title.as_deref(), input.organizer.as_deref())
        .unwrap_or_else(|| format!("TCG+ event {}", input.id));
    name.chars().take(EVENT_NAME_MAX).collect()
}

/// The store: TCG+'s organiser, at most `STORE_MAX` characters (the database refuses a longer one, and the event with it).
fn store_of(input: &TcgEvent) -> String {
    let store = non_blank(input.organizer.as_deref()).unwrap_or_default();
    store.chars().take(STORE_MAX).collect()
}

/// The text, trimmed, when it isn't blank.
pub(crate) fn non_blank(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned)
}

/// The day of the start: the first ten characters of TCG+'s date, as its local day.
fn date_of(start: Option<&str>) -> Result<String, MapError> {
    start
        .map(str::trim)
        .and_then(|s| s.get(..10))
        .filter(|day| is_iso_date(day))
        .map(str::to_owned)
        .ok_or(MapError::NoDate)
}

/// How many players entered: the standings' rows, else the applicants TCG+ counts; `None` when neither is a count.
pub(crate) fn players_of(input: &TcgEvent) -> Option<u32> {
    let rows = u32::try_from(input.standings.len()).ok().filter(|n| *n > 0);
    rows.or(input.applicants).filter(|n| is_count(*n))
}

/// Where the player finished: the own row's rank, once the event is over (before, a rank is only a standing), and
/// only when it fits the field.
fn placement_of(input: &TcgEvent, players: Option<u32>) -> Option<u32> {
    if input.outcome != Outcome::Finished {
        return None;
    }
    input
        .standings
        .iter()
        .zip(1u32..)
        .find(|(row, _)| row.is_self)
        .map(|(row, position)| row.rank.filter(|r| *r >= 1).unwrap_or(position))
        .filter(|place| is_count(*place) && players.is_none_or(|n| *place <= n))
}

/// Whether the player left before the end: the event is over, it is Swiss only, and they played fewer rounds than it
/// has. Only then: in an event with a top cut, the Swiss round count is not yet verified (TODO 46), so a player out of
/// the cut is not read as a drop.
fn dropped_of(input: &TcgEvent, rounds_played: usize) -> bool {
    input.outcome == Outcome::Finished
        && input.stages == Stages::SwissOnly
        && input
            .swiss_rounds
            .is_some_and(|total| usize::try_from(total).is_ok_and(|total| rounds_played < total))
}

/// The leader, when TCG+'s registered deck gives one the catalogue knows.
fn leader_of(input: &TcgEvent, known_leader: &dyn Fn(&str) -> bool) -> Option<String> {
    input
        .leader
        .as_deref()
        .filter(|code| known_leader(code))
        .map(str::to_owned)
}

/// Maps `input` into an event to store. `known_leader` tells whether a card code is a leader in the catalogue, and
/// `set_on_day` gives the set an event of that day (`YYYY-MM-DD`) was played in, when the catalogue knows one.
///
/// # Errors
/// [`MapError::NoDate`] when TCG+ gives no start date.
pub fn map_event(
    input: &TcgEvent,
    known_leader: &dyn Fn(&str) -> bool,
    set_on_day: &dyn Fn(&str) -> Option<String>,
) -> Result<Mapped, MapError> {
    let date = date_of(input.start.as_deref())?;
    let set_code = set_on_day(&date);
    let rounds = rounds_of(input);
    let players = players_of(input);
    let event = ImportedEvent {
        tcg_plus_event_id: input.id,
        refreshed_at: input.refreshed_at.clone(),
        name: name_of(input),
        event_type: event_type_of(input.series_title.as_deref()),
        date,
        leader: leader_of(input, known_leader),
        notes: String::new(),
        store: store_of(input),
        place: input.place,
        placement: placement_of(input, players),
        players,
        dropped: dropped_of(input, input.rounds.len()),
        set_code,
        finished: input.outcome == Outcome::Finished,
        rounds: rounds.rounds,
    };
    Ok(Mapped {
        event,
        skipped_rounds: rounds.skipped,
        contradicted_rounds: rounds.contradicted,
    })
}
