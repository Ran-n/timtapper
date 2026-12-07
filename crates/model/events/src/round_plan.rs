/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:04.839309
+ Revised: 	2026/12/05 21:44:37.836397
*/

//! What adding or changing a round does to its opponent, kind, best-of and games (`add_round` and `update_round`
//! in `events/repository.py`).

use crate::checks::check_best_of;
use crate::{Kind, NewRound, Refusal, Round, RoundChange};

/// What a new round becomes: its opponent, kind, best-of and how many empty games it gets (a bye: none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundPlan {
    /// The opponent's card code; none for a bye.
    pub opponent: Option<String>,
    /// Swiss, top cut or bye.
    pub kind: Kind,
    /// The stored best-of (a bye: 1).
    pub best_of: u8,
    /// `Some(n)`: games 1 to `n` exist afterwards and no others (a bye: 0); `None`: the games stay as they are.
    pub games: Option<u8>,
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
        });
    }
    let opponent = new.opponent.clone().ok_or(Refusal::OpponentRequired)?;
    let best_of = check_best_of(new.best_of.unwrap_or_else(|| new.kind.default_best_of()))?;
    Ok(RoundPlan {
        opponent: Some(opponent),
        kind: new.kind,
        best_of,
        games: Some(best_of),
    })
}

/// The plan for changing `round`. Swiss to top cut and back also switches the best-of to that stage's usual
/// one, unless that would drop games already noted; making it a bye drops its opponent and games; making a bye
/// a played round needs an opponent.
///
/// # Errors
/// [`Refusal::InvalidBestOf`], [`Refusal::ByeHasNoOpponent`] or [`Refusal::OpponentRequired`].
pub fn plan_round_change(round: &Round, change: &RoundChange) -> Result<RoundPlan, Refusal> {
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
        });
    }
    let opponent = opponent.ok_or(Refusal::OpponentRequired)?;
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
        opponent: Some(opponent),
        kind,
        best_of: games.unwrap_or(round.best_of),
        games,
    })
}
