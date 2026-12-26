/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:14:58.609594
+ Revised: 	2026/12/26 02:25:15.136805
*/

//! What an event in progress says about the tops still open (`timtapper_ui_shared::Tops` shows it): the record so far,
//! the latest standings table when TCG+ gave one, and the chance of winning each round to come from your past matches.

use std::cell::RefCell;

use timtapper_events::{Event, GameResult, Kind, Record, Round, StandingRow};
use timtapper_standings::{
    Ask, Field, MAX_ROUNDS, Memo, Outlook, Race, Seat, Table, chance_against, format_for, general_chance,
};
use timtapper_stats::History;
use timtapper_ui_shared::Reach;

use crate::named_opponent::round_name;

thread_local! {
    /// The exact answers already computed on this thread (the screen draws on one).
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

/// Whether the event is still in its Swiss rounds, as far as it says: no placement, not dropped or finished, no top cut
/// round yet.
#[must_use]
pub fn in_swiss(event: &Event) -> bool {
    let cut = event.rounds.iter().any(|r| r.kind == Kind::TopCut);
    !cut && !event.finished && !event.dropped && event.placement.is_none()
}

/// The Swiss rounds the event has: `set` by hand, else the rules' number for its players; never fewer than played.
/// `None` when neither says.
#[must_use]
pub fn swiss_rounds(event: &Event, set: Option<usize>) -> Option<usize> {
    let rounds = set.or_else(|| format_for(event.players?).map(|f| f.rounds))?;
    Some(rounds.max(played(event))).filter(|n| *n <= MAX_ROUNDS)
}

/// How many Swiss rounds have a result.
#[must_use]
pub fn played(event: &Event) -> usize {
    results(event).count()
}

/// The decided Swiss rounds (byes are wins): their numbers and results.
fn results(event: &Event) -> impl Iterator<Item = (u32, GameResult)> + '_ {
    let swiss = event.rounds.iter().filter(|r| r.kind != Kind::TopCut);
    swiss.filter_map(|r| Some((r.round_no, r.result()?)))
}

/// The answer for `event`, which has `rounds` Swiss rounds, from the `latest` table (its round and rows) and your
/// `history` (`None` when unread: every round is even then); `None` with no player count, or a record that can't be worked out.
#[must_use]
pub fn reach_of(
    event: &Event,
    rounds: usize,
    latest: Option<(u32, &[StandingRow])>,
    history: Option<&History>,
) -> Option<Reach> {
    let (race, table, outlook) = latest
        .and_then(|(round, rows)| from_table(event, rounds, round, rows))
        .or_else(|| fresh(event, rounds))?;
    let overall = history.map(|h| h.overall);
    let general = overall.map_or(0.5, |o| general_chance(o.wins, o.games()));
    let held = table.as_ref().map_or(0, |t| t.round);
    let against = being_played(event, held).and_then(|round| {
        let record = history?.against(round)?;
        Some((record, round_name(round)?.to_owned()))
    });
    let mut chances = vec![general];
    if let Some((record, _)) = &against {
        chances.insert(0, chance_against(general, record.wins, record.games()));
    }
    Some(Reach {
        ask: Ask { race, table, chances },
        outlook,
        overall,
        against,
        standings_unread: false,
    })
}

/// The round being played: the last one, when it has no result yet and the table in use, of round `held` (0 for none),
/// doesn't count it already.
fn being_played(event: &Event, held: usize) -> Option<&Round> {
    event
        .rounds
        .last()
        .filter(|r| r.kind == Kind::Swiss && r.result().is_none())
        .filter(|r| usize::try_from(r.round_no).is_ok_and(|no| no > held))
}

/// The event from its own record, in a field nothing else is known about.
fn fresh(event: &Event, rounds: usize) -> Option<(Race, Option<Table>, Outlook)> {
    let record = Record::of(results(event).map(|(_, result)| result));
    let race = Race {
        players: event.players?,
        rounds,
        played: record.games(),
        wins: record.wins,
    };
    let outlook = MEMO.with(|m| m.borrow_mut().race(race))?;
    Some((race, None, outlook))
}

/// The event from the table of `round`, with the results of the rounds after it; `None` when the table doesn't fit (no
/// own row, or wins past its round).
fn from_table(
    event: &Event,
    rounds: usize,
    round: u32,
    rows: &[StandingRow],
) -> Option<(Race, Option<Table>, Outlook)> {
    let own = seat(rows.iter().find(|row| row.is_self)?);
    let held = usize::try_from(round).ok()?;
    let rounds = rounds.max(held);
    let since = Record::of(results(event).filter(|(no, _)| *no > round).map(|(_, result)| result));
    let race = Race {
        players: u32::try_from(rows.len()).ok()?,
        rounds,
        played: held + since.games(),
        wins: own.wins + since.wins,
    };
    let mut counts = vec![0_u32; rounds + 1];
    for row in rows {
        *counts.get_mut(usize::try_from(row.wins).ok()?)? += 1;
    }
    let field = Field {
        counts,
        played: held,
        rounds,
        wins: own.wins,
        since: (since.games() > 0).then_some((race.played, race.wins)),
    };
    let outlook = MEMO.with(|m| m.borrow_mut().outlook(&field))?;
    let others = rows.iter().filter(|row| !row.is_self).map(seat).collect();
    let table = Table {
        round: held,
        own,
        others,
    };
    Some((race, Some(table), outlook))
}

/// A row as the simulation starts from it: TCG+ gives the opponents' win rate in percent.
fn seat(row: &StandingRow) -> Seat {
    Seat {
        wins: usize::try_from(row.wins).unwrap_or(usize::MAX),
        omw: row.omw.map(|percent| percent / 100.0),
    }
}

#[cfg(test)]
mod tests {
    use timtapper_events::{Event, Game, GameResult, Round, StandingRow};
    use timtapper_stats::History;

    use super::{in_swiss, reach_of, swiss_rounds};
    use crate::fixtures::{manual_event, standing_rows, tcg_event, tcg_round};

    fn decided(round_no: u32, result: GameResult) -> Round {
        Round {
            games: vec![Game {
                game_no: 1,
                result: Some(result),
                went_first: None,
                chose_turn: None,
            }],
            ..tcg_round(round_no)
        }
    }

    fn running(rounds: Vec<Round>) -> Event {
        Event {
            placement: None,
            rounds,
            ..tcg_event()
        }
    }

    /// 32 players after round 1: 16 won. The own row (the first) won.
    fn after_one() -> Vec<StandingRow> {
        let mut rows = standing_rows(32, 1);
        for (index, row) in rows.iter_mut().enumerate() {
            row.wins = u32::from(index < 16);
        }
        rows
    }

    #[test]
    fn an_event_before_its_first_result_already_has_an_answer() {
        let event = Event {
            players: Some(32),
            placement: None,
            ..manual_event()
        };
        let reach = reach_of(&event, 5, None, Some(&History::default())).expect("an answer");
        assert_eq!((reach.ask.race.played, reach.outlook.best()), (0, 1));
        assert_eq!(reach.ask.chances, [0.5], "nothing is known: a coin");
    }

    #[test]
    fn the_rounds_are_the_ones_set_else_the_rules_and_never_fewer_than_played() {
        let mut event = running(Vec::new());
        assert_eq!(swiss_rounds(&event, None), Some(5));
        assert_eq!(swiss_rounds(&event, Some(4)), Some(4));
        event.rounds = (1..=6).map(|n| decided(n, GameResult::Win)).collect();
        assert_eq!(swiss_rounds(&event, Some(4)), Some(6));
        event.players = None;
        assert_eq!(swiss_rounds(&event, None), None);
    }

    #[test]
    fn a_result_after_the_table_is_added_to_it() {
        let event = running(vec![decided(1, GameResult::Win), decided(2, GameResult::Loss)]);
        let rows = after_one();
        let reach = reach_of(&event, 5, Some((1, &rows)), Some(&History::default())).expect("an answer");
        let race = reach.ask.race;
        assert_eq!((race.players, race.played, race.wins), (32, 2, 1));
        assert_eq!(
            reach.ask.table.map(|t| (t.round, t.own.wins, t.others.len())),
            Some((1, 1, 31))
        );
        assert!(reach.outlook.at(5).is_none(), "one round is lost: 5-0 is gone");
    }

    #[test]
    fn a_table_that_does_not_fit_gives_way_to_the_record_alone() {
        let event = running(vec![decided(1, GameResult::Win)]);
        let mut rows = after_one();
        rows[0].is_self = false;
        let reach = reach_of(&event, 5, Some((1, &rows)), Some(&History::default())).expect("an answer");
        assert_eq!(reach.ask.table, None);
        assert_eq!((reach.ask.race.played, reach.ask.race.wins), (1, 1));
    }

    #[test]
    fn the_round_being_played_counts_your_record_against_that_person() {
        let past = Event {
            id: 2,
            ..running(vec![decided(1, GameResult::Loss), decided(2, GameResult::Loss)])
        };
        let event = running(vec![tcg_round(1)]);
        let history = History::of(&[past, event.clone()]);
        let reach = reach_of(&event, 5, None, Some(&history)).expect("an answer");
        let (record, name) = reach.against.expect("a record against them");
        assert_eq!((record.label().as_str(), name.as_str()), ("0-2", "Alex Tester"));
        assert!(reach.ask.chances[0] < reach.ask.chances[1], "{:?}", reach.ask.chances);
    }

    #[test]
    fn a_round_the_table_already_counts_is_not_the_one_being_played() {
        let past = Event {
            id: 2,
            ..running(vec![decided(1, GameResult::Loss), decided(2, GameResult::Loss)])
        };
        let event = running(vec![tcg_round(1)]);
        let history = History::of(&[past, event.clone()]);
        let reach = reach_of(&event, 5, Some((1, &after_one())), Some(&history)).expect("an answer");
        assert_eq!(reach.ask.race.played, 1, "the table's round");
        assert_eq!(reach.against, None);
        assert_eq!(reach.ask.chances.len(), 1, "the next opponent isn't known");
    }

    #[test]
    fn a_placed_dropped_or_finished_event_is_over() {
        assert!(in_swiss(&running(Vec::new())));
        assert!(!in_swiss(&tcg_event()), "placed");
        assert!(!in_swiss(&Event {
            dropped: true,
            ..running(Vec::new())
        }));
        assert!(!in_swiss(&Event {
            finished: true,
            ..running(Vec::new())
        }));
    }
}
