/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:20:56.387842
+ Revised: 	2026/12/15 20:14:29.556041
*/

//! The rules that move a choice to the next one: a round's kind after the last round, and a badge's value through its
//! cycle (the taps of the cycler badges). Pure, so the screens and their tests share them.

use timtapper_events::{Event, Kind};

/// The kind a new round continues with: top cut after top cut, else Swiss (a bye is a Swiss round).
#[must_use]
pub fn next_kind(event: &Event) -> Kind {
    match event.rounds.last() {
        Some(last) if last.kind == Kind::TopCut => Kind::TopCut,
        _ => Kind::Swiss,
    }
}

/// The value after `value` in `cycle`, wrapping; an unknown value starts the cycle over (`_next`).
#[must_use]
pub fn next_in<T: PartialEq + Copy>(value: T, cycle: &[T]) -> T {
    cycle
        .iter()
        .position(|v| *v == value)
        .map_or(cycle[0], |at| cycle[(at + 1) % cycle.len()])
}
