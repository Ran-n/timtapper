/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:26.376876
+ Revised: 	2026/12/21 14:20:48.662001
*/

//! One Swiss round at the level of win counts: how the players of each win group pair, and which counts the round
//! can leave.
//!
//! The rules (Bandai Tournament Rules Manual): round 1 is random; after that players pair within their win group;
//! an odd group sends one player down to the next group, where that player plays a player of that group (the
//! pair-down); with an odd total, one player (in the lowest group) gets a bye, which is a win. Players are
//! interchangeable here, so the round is tracked as the number of players in each group, plus the one player the
//! caller asks about (the tracked player). Rematches are not ruled out (the rule only avoids them where it can, and
//! the bounds must not depend on that choice).
//!
//! Every choice the rules leave open is a branch: which player is the bye, the pair-down, and each match's winner.
//! [`round_outcomes`] returns every count vector and tracked result those branches can reach.

use std::collections::BTreeSet;

/// Where the tracked player stands in the round being paired.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tracked {
    /// Still in its group, not yet paired.
    Unseen,
    /// Sent down as a pair-down, its match not yet played.
    Carried,
    /// Its result is known: its wins after the round.
    Done(usize),
}

/// A player sent down to the next group: the win count it had before the round, and whether it is the tracked one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Carry {
    origin: usize,
    tracked: bool,
}

/// A round part-way through its groups: the counts of the next round, the player sent down, the tracked player.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Partial {
    next: Vec<u32>,
    carry: Option<Carry>,
    tracked: Tracked,
}

/// Every win-count vector a round can leave from `counts` (players per win count, indexed by wins; the tracked
/// player is one of them, in group `tracked`), with the tracked player's wins after the round.
///
/// `counts` must be as long as the most rounds (`R + 1` for `R` rounds); the result is too.
#[must_use]
pub fn round_outcomes(counts: &[u32], tracked: usize) -> BTreeSet<(Vec<u32>, usize)> {
    let mut out = BTreeSet::new();
    for (pool, start) in bye_starts(counts, tracked) {
        for done in pair_groups(&pool, start, tracked) {
            if let Tracked::Done(wins) = done.tracked {
                out.insert((done.next, wins));
            }
        }
    }
    out
}

/// The pools after the bye (an odd total gives one player in the lowest group a win), with the partial round for
/// each choice of bye: the tracked player, or another player of that group.
fn bye_starts(counts: &[u32], tracked: usize) -> Vec<(Vec<u32>, Partial)> {
    let total: u32 = counts.iter().sum();
    let zeros = vec![0; counts.len()];
    let plain = Partial {
        next: zeros.clone(),
        carry: None,
        tracked: Tracked::Unseen,
    };
    if total == 0 {
        return Vec::new();
    }
    if total.is_multiple_of(2) {
        return vec![(counts.to_vec(), plain)];
    }
    let Some(low) = counts.iter().position(|&n| n > 0) else {
        return Vec::new();
    };
    let mut pool = counts.to_vec();
    pool[low] -= 1;
    let mut next = zeros;
    next[low + 1] += 1;
    let bye = Partial { next, ..plain };
    let mut starts = Vec::new();
    if tracked == low {
        let by_tracked = Partial {
            tracked: Tracked::Done(low + 1),
            ..bye.clone()
        };
        starts.push((pool.clone(), by_tracked));
    }
    let others = counts[low] - u32::from(tracked == low);
    if others >= 1 {
        starts.push((pool, bye));
    }
    starts
}

/// Runs the groups from the top down, keeping every distinct partial round.
fn pair_groups(pool: &[u32], start: Partial, tracked: usize) -> BTreeSet<Partial> {
    let mut states = BTreeSet::from([start]);
    for group in (0..pool.len()).rev() {
        let mut next_states = BTreeSet::new();
        for state in &states {
            next_states.extend(step_group(pool[group], group, state, tracked));
        }
        states = next_states;
    }
    states.retain(|s| s.carry.is_none());
    states
}

/// The group being paired: its index (wins), its players, and whether the tracked player is among them.
#[derive(Debug, Clone, Copy)]
struct Group {
    index: usize,
    players: u32,
    here: bool,
}

/// One group, with the player sent down from the group above (if any) and this group's own players. Returns every
/// partial round after it.
fn step_group(players: u32, index: usize, state: &Partial, tracked: usize) -> Vec<Partial> {
    if players == 0 {
        return vec![state.clone()];
    }
    let group = Group {
        index,
        players,
        here: state.tracked == Tracked::Unseen && tracked == index,
    };
    match state.carry {
        Some(carry) => cross_match(group, state, carry),
        None => pair_remaining(group, state.clone()),
    }
}

/// The pair-down: the player sent down from above plays one player of this group, against each possible winner.
fn cross_match(group: Group, state: &Partial, carry: Carry) -> Vec<Partial> {
    let mut out = Vec::new();
    // the opponent is the tracked player (when it is in this group and not the one sent down), or another player
    let mut opponents = Vec::new();
    if group.here && !carry.tracked {
        opponents.push(true);
    }
    if group.players > u32::from(group.here) {
        opponents.push(false);
    }
    for by_tracked in opponents {
        for carry_wins in [true, false] {
            let carry_after = carry.origin + usize::from(carry_wins);
            let opponent_after = group.index + usize::from(!carry_wins);
            let mut next = state.next.clone();
            next[carry_after] += 1;
            next[opponent_after] += 1;
            let mut after = Partial {
                next,
                carry: None,
                tracked: state.tracked,
            };
            if carry.tracked {
                after.tracked = Tracked::Done(carry_after);
            } else if by_tracked {
                after.tracked = Tracked::Done(opponent_after);
            }
            let left = Group {
                players: group.players - 1,
                here: group.here && !by_tracked,
                ..group
            };
            out.extend(pair_remaining(left, after));
        }
    }
    out
}

/// The players of one group left after any cross match (the tracked one among them when `here`): even counts pair
/// off within the group; an odd count sends one player down (the tracked one or another).
fn pair_remaining(group: Group, state: Partial) -> Vec<Partial> {
    let Group { index, players, here } = group;
    if players == 0 {
        return vec![state];
    }
    let mut out = Vec::new();
    if players.is_multiple_of(2) {
        push_pairs(group, players / 2, state, &mut out);
        return out;
    }
    if players > u32::from(here) {
        let sent = Partial {
            carry: Some(Carry {
                origin: index,
                tracked: false,
            }),
            ..state.clone()
        };
        push_pairs(group, (players - 1) / 2, sent, &mut out);
    }
    if here {
        let sent = Partial {
            carry: Some(Carry {
                origin: index,
                tracked: true,
            }),
            tracked: Tracked::Carried,
            ..state
        };
        push_pairs(Group { here: false, ..group }, (players - 1) / 2, sent, &mut out);
    }
    out
}

/// `pairs` matches of one group, each one winner to the group above and one loser to the group. When the tracked
/// player is among them (`group.here`), it wins or loses its match: both branches.
fn push_pairs(group: Group, pairs: u32, mut state: Partial, out: &mut Vec<Partial>) {
    state.next[group.index + 1] += pairs;
    state.next[group.index] += pairs;
    if group.here {
        for wins in [group.index + 1, group.index] {
            let mut branch = state.clone();
            branch.tracked = Tracked::Done(wins);
            out.push(branch);
        }
    } else {
        out.push(state);
    }
}
