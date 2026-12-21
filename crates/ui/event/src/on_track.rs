/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:40:00.000000
+ Revised: 	2026/12/21 15:20:58.609284
*/

//! The "On track for" line of a running event: the best and worst rank the record can still reach, exactly (the
//! standings math's bounds). On a linked event with a stored standings table the field is the real win distribution
//! after the last table's round; otherwise the field is fresh, from the field size and the manual's rounds. The bounds
//! are memoised, so a redraw of the screen costs a lookup, not a search.

use std::cell::RefCell;

use timtapper_events::{Event, Kind, Projection, StandingRow};
use timtapper_standings::{Field, Memo, Outlook, Race, format_for};

thread_local! {
    /// The answers already computed on this thread (the screen draws on one).
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

/// The best and worst rank the record can still reach, as the screen shows it: `from` is the best, `to` the worst.
#[must_use]
pub fn on_track(event: &Event, latest: Option<(u32, &[StandingRow])>) -> Option<Projection> {
    let players = event.players?;
    if event.placement.is_some() || event.dropped {
        return None;
    }
    let outlook = match latest.and_then(|(round, rows)| live_field(rows, round, event)) {
        Some(field) => MEMO.with(|m| m.borrow_mut().outlook(&field))?,
        None => fresh_outlook(event, players)?,
    };
    Some(projection(&outlook, players))
}

/// The ranks an outlook spans: from its best to its worst, in a field of `players`.
fn projection(outlook: &Outlook, players: u32) -> Projection {
    Projection {
        from: outlook.best(),
        to: outlook.worst().max(outlook.best()),
        players,
    }
}

/// The field as a standings table of round `round` gives it, with the rounds the event has (the manual's count, and
/// never fewer than played); `None` when the table doesn't fit the event (no own row, or a win count past the rounds).
fn live_field(rows: &[StandingRow], round: u32, event: &Event) -> Option<Field> {
    let own = rows.iter().find(|row| row.is_self)?;
    let played = usize::try_from(round).ok()?;
    let rounds = swiss_rounds(event.players?)?.max(played);
    let mut counts = vec![0_u32; rounds + 1];
    for row in rows {
        let wins = usize::try_from(row.wins).ok()?;
        *counts.get_mut(wins)? += 1;
    }
    Some(Field {
        counts,
        played,
        rounds,
        wins: usize::try_from(own.wins).ok()?,
    })
}

/// The fresh race of the event, from its own record: the Swiss rounds decided so far and the wins among them.
fn fresh_outlook(event: &Event, players: u32) -> Option<Outlook> {
    let decided: Vec<_> = event
        .rounds
        .iter()
        .filter(|r| r.kind != Kind::TopCut)
        .filter_map(timtapper_events::Round::result)
        .collect();
    if decided.is_empty() {
        return None;
    }
    let wins = decided
        .iter()
        .filter(|r| **r == timtapper_events::GameResult::Win)
        .count();
    let rounds = swiss_rounds(players)?.max(decided.len());
    let race = Race {
        players,
        rounds,
        played: decided.len(),
        wins,
    };
    MEMO.with(|m| m.borrow_mut().race(race))
}

/// The Swiss rounds the manual gives a field of `players`.
fn swiss_rounds(players: u32) -> Option<usize> {
    format_for(players).map(|f| f.rounds)
}

#[cfg(test)]
mod tests {
    use super::on_track;
    use crate::fixtures::{manual_event, standing_rows, tcg_event};

    #[test]
    fn a_fresh_record_gives_an_exact_range_once_a_round_is_decided() {
        let mut event = manual_event();
        event.players = Some(32);
        assert_eq!(on_track(&event, None), None, "no decided round yet");
        event.rounds = crate::fixtures::tcg_event().rounds;
        event.rounds[0].games = Vec::new();
        assert_eq!(on_track(&event, None), None, "a round without a result doesn't count");
    }

    #[test]
    fn a_placed_or_dropped_event_has_no_line() {
        let mut event = tcg_event();
        event.placement = Some(3);
        assert_eq!(on_track(&event, None), None);
        event.placement = None;
        event.dropped = true;
        assert_eq!(on_track(&event, None), None);
    }

    #[test]
    fn a_table_with_no_own_row_falls_back_to_the_fresh_field() {
        let event = tcg_event();
        let rows = standing_rows(8, 0);
        assert_eq!(on_track(&event, Some((1, &rows))), on_track(&event, None));
    }

    #[test]
    fn a_live_table_gives_a_range_inside_the_field() {
        let mut event = tcg_event();
        event.placement = None;
        let mut rows = standing_rows(32, 5);
        for (index, row) in rows.iter_mut().enumerate() {
            row.wins = u32::from(index % 2 == 0);
            row.losses = 1 - row.wins;
        }
        let line = on_track(&event, Some((1, &rows))).expect("a live line");
        assert!(line.from >= 1 && line.from <= line.to && line.to <= 32, "{line:?}");
    }
}
