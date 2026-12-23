/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:04.839309
+ Revised: 	2026/12/23 00:59:21.559537
*/

//! What adding or changing a round does to its opponent, kind, best-of and games (`add_round` and `update_round`
//! in `events/repository.py`).

use crate::checks::{check_best_of, checked_opponent_name};
use crate::{Kind, NewRound, Refusal, Round, RoundChange, Source};

/// What a new round becomes: its opponent, kind, best-of and how many empty games it gets (a bye: none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundPlan {
    /// The opponent's card code; none for a bye, and for a gathered round whose leader is still to be picked.
    pub opponent: Option<String>,
    /// Swiss, top cut or bye.
    pub kind: Kind,
    /// The stored best-of (a bye: 1).
    pub best_of: u8,
    /// `Some(n)`: games 1 to `n` exist afterwards and no others (a bye: 0); `None`: the games stay as they are.
    pub games: Option<u8>,
    /// The opponent's name the change sets (`Some(None)` clears it); `None` leaves it as it is.
    pub opponent_name: Option<Option<String>>,
}

/// The plan for a new round.
///
/// # Errors
/// [`Refusal::ByeHasNoOpponent`], [`Refusal::OpponentRequired`] or [`Refusal::InvalidBestOf`].
pub fn plan_new_round(new: &NewRound) -> Result<RoundPlan, Refusal> {
    if new.kind == Kind::Bye {
        if new.opponent.is_some() {
            return Err(Refusal::ByeHasNoOpponent);
        }
        return Ok(RoundPlan {
            opponent: None,
            kind: Kind::Bye,
            best_of: 1,
            games: Some(0),
            opponent_name: None,
        });
    }
    let opponent = new.opponent.clone().ok_or(Refusal::OpponentRequired)?;
    let best_of = check_best_of(new.best_of.unwrap_or_else(|| new.kind.default_best_of()))?;
    Ok(RoundPlan {
        opponent: Some(opponent),
        kind: new.kind,
        best_of,
        games: Some(best_of),
        opponent_name: None,
    })
}

/// The plan for changing `round`. Swiss to top cut and back also switches the best-of to that stage's usual
/// one, unless that would drop games already noted; making it a bye drops its opponent and games; making a bye
/// a played round needs an opponent.
///
/// A change that would drop a game holding a result or a turn order is refused, unless the change says it was
/// confirmed ([`RoundChange::drop_noted`]): losing a noted game is never a side effect of another edit.
///
/// # Errors
/// [`Refusal::InvalidBestOf`], [`Refusal::ByeHasNoOpponent`], [`Refusal::OpponentRequired`] or
/// [`Refusal::NotedGamesWouldBeDropped`].
pub fn plan_round_change(round: &Round, change: &RoundChange) -> Result<RoundPlan, Refusal> {
    let mut plan = change_plan(round, change)?;
    let drops_noted = plan.games.is_some_and(|kept| round.noted_beyond(kept));
    if drops_noted && !change.drop_noted {
        return Err(Refusal::NotedGamesWouldBeDropped);
    }
    plan.opponent_name = change.opponent_name.as_deref().map(checked_opponent_name).transpose()?;
    Ok(plan)
}

/// The plan for `change` to `round`, whatever games it drops.
///
/// A change to a bye keeps no best-of: a bye has no games, so its best-of is 1 with none, and a best-of given along
/// with the bye is checked (1 or 3) but then ignored. The contract is the Python app's: a bye stores no games.
fn change_plan(round: &Round, change: &RoundChange) -> Result<RoundPlan, Refusal> {
    let best_of = change.best_of.map(check_best_of).transpose()?;
    let kind = change.kind.unwrap_or(round.kind);
    let current = round.opponent.as_ref().map(|l| l.code.clone());
    let opponent = change.opponent.clone().unwrap_or(current);
    if kind == Kind::Bye {
        if change.opponent.as_ref().is_some_and(Option::is_some) {
            return Err(Refusal::ByeHasNoOpponent);
        }
        return Ok(RoundPlan {
            opponent: None,
            kind,
            best_of: 1,
            games: Some(0),
            opponent_name: None,
        });
    }
    let opponent = match opponent {
        Some(code) => Some(code),
        // a gathered round may stay without its leader ("leader to fill"); a manual one needs one, as before
        None if round.source == Source::TcgPlus => None,
        None => return Err(Refusal::OpponentRequired),
    };
    let switched = kind != round.kind && round.kind != Kind::Bye && best_of.is_none();
    let usual = kind.default_best_of();
    let best_of = match best_of {
        None if switched && !round.noted_beyond(usual) => Some(usual),
        other => other,
    };
    let games = if round.kind == Kind::Bye {
        Some(best_of.unwrap_or(usual))
    } else {
        best_of.filter(|b| *b != round.best_of)
    };
    Ok(RoundPlan {
        opponent,
        kind,
        best_of: games.unwrap_or(round.best_of),
        games,
        opponent_name: None,
    })
}
