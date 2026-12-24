/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 21:50:28.421254
+ Revised: 	2026/12/24 21:50:28.421254
*/

//! Which of a hand-made event's rounds each round of its TCG+ copy is, before the two are merged. They are the same by
//! number, except when a round was deleted from the copy: the later ones are a number too low then. Only an opponent
//! both sides name (by name, or by the leader the person picked) tells it; without one, the numbers stand.

use timtapper_events::Round;

/// How much says that two rounds are the same one: the same opponent's name, the same opponent's leader.
fn likeness(copy: &Round, own: &Round) -> u32 {
    let name = |round: &Round| {
        let name = round.opponent_name.as_deref().map(|name| name.trim().to_lowercase());
        name.filter(|name| !name.is_empty())
    };
    let leader = |round: &Round| round.opponent.as_ref().map(|leader| leader.code.clone());
    let same = |a: Option<String>, b: Option<String>| u32::from(a.is_some() && a == b);
    same(name(copy), name(own)) + same(leader(copy), leader(own))
}

/// The most likeness that the copy's rounds from `i` on can have with the event's from `j` on, kept in order: by `i`,
/// then by `j`. `None` where they don't fit.
fn best(copy: &[Round], own: &[Round]) -> Vec<Vec<Option<u32>>> {
    let mut table = vec![vec![None; own.len() + 1]; copy.len()];
    table.push(vec![Some(0); own.len() + 1]);
    for i in (0..copy.len()).rev() {
        for j in (0..own.len()).rev() {
            let paired = table[i + 1][j + 1].map(|rest| rest + likeness(&copy[i], &own[j]));
            table[i][j] = paired.max(table[i][j + 1]);
        }
    }
    table
}

/// The likeness of the rounds paired by their numbers.
fn by_number(copy: &[Round], own: &[Round]) -> u32 {
    let same = |round: &Round| own.iter().find(|r| r.round_no == round.round_no);
    copy.iter().filter_map(|r| same(r).map(|o| likeness(r, o))).sum()
}

/// The copy's rounds that go up to another number, as (now, wanted) in ascending order; none when the numbers pair the
/// two events as well as anything else does.
pub(crate) fn moves(copy: &[Round], own: &[Round]) -> Vec<(u32, u32)> {
    let table = best(copy, own);
    if table[0][0].is_none_or(|most| most <= by_number(copy, own)) {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut j = 0;
    for (i, round) in copy.iter().enumerate() {
        // the first of the event's rounds that still gives the most
        while table[i + 1][j + 1].map(|rest| rest + likeness(round, &own[j])) != table[i][j] {
            j += 1;
        }
        found.push((round.round_no, own[j].round_no));
        j += 1;
    }
    if found.iter().any(|(now, wanted)| wanted < now) {
        return Vec::new();
    }
    found.retain(|(now, wanted)| now != wanted);
    found
}
