/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:39:44.651510
+ Revised: 	2026/12/23 00:59:27.050288
*/

//! The opponent's name suggestions of the round editor: the names stored, one per person (the Opponents section's
//! identity, `opponent_key`), most played first, and filtered by what is typed, folded the same way (`fold_name`), so
//! "alex" offers "Alex Tester". The names are other people's personal data: they are never logged.

use std::collections::{BTreeMap, BTreeSet};

use timtapper_events::NameCount;

use crate::opponents::{OpponentKey, fold_name, opponent_key};

/// One person among the stored names: the spelling most rounds use, and how many rounds they have.
struct Person {
    name: String,
    best: u32,
    rounds: u32,
}

/// The names to suggest for `typed`, at most `limit`: one per person, the most played first, then by name. Every
/// name is offered when nothing is typed.
#[must_use]
pub fn name_suggestions(counts: &[NameCount], typed: &str, limit: usize) -> Vec<String> {
    let members = members_of(counts);
    let mut people: BTreeMap<OpponentKey, Person> = BTreeMap::new();
    for count in counts {
        let key = opponent_key(count.member.as_deref(), &fold_name(&count.name), &members);
        let person = people.entry(key).or_insert_with(|| Person {
            name: count.name.clone(),
            best: 0,
            rounds: 0,
        });
        person.rounds += count.count;
        if count.count > person.best || (count.count == person.best && count.name < person.name) {
            person.name.clone_from(&count.name);
            person.best = count.count;
        }
    }
    let typed = fold_name(typed);
    let mut found: Vec<&Person> = people
        .values()
        .filter(|person| fold_name(&person.name).contains(&typed))
        .collect();
    found.sort_by(|a, b| b.rounds.cmp(&a.rounds).then_with(|| a.name.cmp(&b.name)));
    found.into_iter().take(limit).map(|p| p.name.clone()).collect()
}

/// The member numbers each folded name belongs to, over the stored names that have both.
fn members_of(counts: &[NameCount]) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for count in counts {
        if let Some(number) = count.member.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            out.entry(fold_name(&count.name)).or_default().insert(number.to_owned());
        }
    }
    out
}
