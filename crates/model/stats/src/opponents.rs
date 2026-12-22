/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:20:14.841540
+ Revised: 	2026/12/22 19:33:18.220397
*/

//! Your record against each person you played (the Stats tab's Opponents section). One person is one row: the TCG+
//! member number when the round has one, otherwise the folded name, joined to a member number when that name belongs
//! to exactly one member number. Names are other people's personal data: they stay on the device and are never logged.

use std::collections::{BTreeMap, BTreeSet};

use timtapper_events::{Event, GameResult, Kind, LeaderRef, Record, fold};

use crate::matchups::by_rate;
use crate::played::MatchResult;
use crate::{Filters, matches};

/// Who a round's opponent is: a TCG+ member number, or (without one) a folded name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum OpponentKey {
    /// The member number, stable across name changes.
    Member(String),
    /// The name as [`fold_name`] folds it, for a round with no member number that no member number is known for.
    Name(String),
}

/// One round against a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpponentRound {
    /// The event's id.
    pub event_id: i64,
    /// The event's name.
    pub event_name: String,
    /// The event's day, `YYYY-MM-DD`.
    pub date: String,
    /// The round's number in its event.
    pub round_no: u32,
    /// Their leader; `None` while the round's leader isn't picked ("Leader to fill").
    pub leader: Option<LeaderRef>,
    /// Won or lost.
    pub result: GameResult,
}

/// Your record against one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpponentStats {
    /// Who the person is.
    pub key: OpponentKey,
    /// The newest spelling of their name.
    pub name: String,
    /// Matches (a best of 3 counts once).
    pub record: Record,
    /// The day of the newest round, `YYYY-MM-DD`.
    pub last_played: String,
    /// Every round against them, newest first.
    pub rounds: Vec<OpponentRound>,
}

/// A name as the identity rules compare it: lowercase, no accents, spaces trimmed and collapsed.
#[must_use]
pub fn fold_name(name: &str) -> String {
    fold(name).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The person a round's opponent is. `member` is the round's member number (blank counts as none), `folded` its folded
/// name, and `members` the member numbers each folded name belongs to (see [`members_by_name`]). A name that belongs
/// to exactly one member number is that member; any other name stays a name of its own.
#[must_use]
pub fn opponent_key(member: Option<&str>, folded: &str, members: &BTreeMap<String, BTreeSet<String>>) -> OpponentKey {
    if let Some(number) = non_blank(member) {
        return OpponentKey::Member(number.to_owned());
    }
    let only = members
        .get(folded)
        .filter(|numbers| numbers.len() == 1)
        .and_then(|numbers| numbers.iter().next());
    match only {
        Some(number) => OpponentKey::Member(number.clone()),
        None => OpponentKey::Name(folded.to_owned()),
    }
}

/// The member numbers each folded name belongs to, over every round of `events` that has both.
#[must_use]
pub fn members_by_name(events: &[Event]) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for round in events.iter().flat_map(|e| &e.rounds) {
        if let (Some(name), Some(number)) = (
            non_blank(round.opponent_name.as_deref()),
            non_blank(round.opponent_member.as_deref()),
        ) {
            out.entry(fold_name(name)).or_default().insert(number.to_owned());
        }
    }
    out
}

/// Whether any round against someone (no byes) of `events` has their name. With none, the section says how to add
/// names.
#[must_use]
pub fn any_named(events: &[Event]) -> bool {
    events
        .iter()
        .flat_map(|e| &e.rounds)
        .filter(|r| r.kind != Kind::Bye)
        .any(|r| non_blank(r.opponent_name.as_deref()).is_some())
}

/// Your record against every person in the events `filters` keep: the most matches first, then the better win rate,
/// then the name. Rounds with no name (and byes) are left out.
#[must_use]
pub fn opponents(events: &[Event], filters: &Filters) -> Vec<OpponentStats> {
    let members = members_by_name(events);
    let event_names: BTreeMap<i64, &str> = events.iter().map(|e| (e.id, e.name.as_str())).collect();
    let mut groups: BTreeMap<OpponentKey, Vec<(String, OpponentRound)>> = BTreeMap::new();
    // matches() is oldest first, so each group is too
    for m in matches(events, filters) {
        let Some(name) = non_blank(m.opponent_name.as_deref()) else {
            continue;
        };
        let key = opponent_key(m.opponent_member.as_deref(), &fold_name(name), &members);
        let event_name = event_names.get(&m.event_id).copied().unwrap_or_default();
        groups
            .entry(key)
            .or_default()
            .push((name.to_owned(), round_of(&m, event_name)));
    }
    let mut out: Vec<OpponentStats> = groups
        .into_iter()
        .filter_map(|(key, seen)| stats_of(key, seen))
        .collect();
    out.sort_by(|a, b| {
        b.record
            .games()
            .cmp(&a.record.games())
            .then_with(|| by_rate(b.record, a.record))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.key.cmp(&b.key))
    });
    out
}

/// The round as the opponents list shows it.
fn round_of(m: &MatchResult, event_name: &str) -> OpponentRound {
    OpponentRound {
        event_id: m.event_id,
        event_name: event_name.to_owned(),
        date: m.order.0.clone(),
        round_no: m.order.2,
        leader: m.opponent.clone(),
        result: m.result,
    }
}

/// One person from their rounds, oldest first: the newest spelling, the record, and the rounds newest first.
fn stats_of(key: OpponentKey, mut seen: Vec<(String, OpponentRound)>) -> Option<OpponentStats> {
    seen.reverse();
    let newest = seen.first()?;
    let name = newest.0.clone();
    let last_played = newest.1.date.clone();
    let record = Record::of(seen.iter().map(|(_, r)| r.result));
    Some(OpponentStats {
        key,
        name,
        record,
        last_played,
        rounds: seen.into_iter().map(|(_, r)| r).collect(),
    })
}

/// The name without surrounding spaces, or `None` when there is nothing left of it.
fn non_blank(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|t| !t.is_empty())
}
