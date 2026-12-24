/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:04.235792
+ Revised: 	2026/12/25 00:04:27.268898
*/

//! The checks a change passes before any storage sees it. Ported from `events/repository.py`; the checks that need
//! the catalogue (does this leader or set exist) are the storage's.

use crate::{EVENT_NAME_MAX, Kind, OPPONENT_NAME_MAX, Refusal, Round, STORE_MAX, is_count, is_iso_date};

/// A checked event name: trimmed, not blank, not too long.
///
/// # Errors
/// [`Refusal::NameRequired`] or [`Refusal::NameTooLong`].
pub fn checked_name(name: &str) -> Result<String, Refusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::NameRequired);
    }
    if name.chars().count() > EVENT_NAME_MAX {
        return Err(Refusal::NameTooLong);
    }
    Ok(name.to_owned())
}

/// A checked opponent's name: trimmed, and `None` when nothing is left of it (the name is then cleared).
///
/// # Errors
/// [`Refusal::OpponentNameTooLong`] past [`crate::OPPONENT_NAME_MAX`] characters.
pub fn checked_opponent_name(name: &str) -> Result<Option<String>, Refusal> {
    let name = name.trim();
    if name.chars().count() > OPPONENT_NAME_MAX {
        return Err(Refusal::OpponentNameTooLong);
    }
    Ok((!name.is_empty()).then(|| name.to_owned()))
}

/// A checked store: as given (an empty one clears it), not too long.
///
/// # Errors
/// [`Refusal::StoreTooLong`] past [`crate::STORE_MAX`] characters.
pub fn checked_store(store: &str) -> Result<String, Refusal> {
    if store.chars().count() > STORE_MAX {
        return Err(Refusal::StoreTooLong);
    }
    Ok(store.to_owned())
}

/// A checked date.
///
/// # Errors
/// [`Refusal::InvalidDate`].
pub fn checked_date(date: &str) -> Result<String, Refusal> {
    if is_iso_date(date) {
        Ok(date.to_owned())
    } else {
        Err(Refusal::InvalidDate)
    }
}

/// A placement, when one is given: 1 to [`crate::COUNT_MAX`].
///
/// # Errors
/// [`Refusal::InvalidPlacement`].
pub fn check_placement(placement: Option<u32>) -> Result<(), Refusal> {
    if placement.is_some_and(|p| !is_count(p)) {
        Err(Refusal::InvalidPlacement)
    } else {
        Ok(())
    }
}

/// A player count, when one is given: 1 to [`crate::COUNT_MAX`].
///
/// # Errors
/// [`Refusal::InvalidPlayers`].
pub fn check_players(players: Option<u32>) -> Result<(), Refusal> {
    if players.is_some_and(|p| !is_count(p)) {
        Err(Refusal::InvalidPlayers)
    } else {
        Ok(())
    }
}

/// A placement within the field: not past the number of players, when both are known.
///
/// # Errors
/// [`Refusal::PlacementPastPlayers`].
pub fn check_place_in_field(placement: Option<u32>, players: Option<u32>) -> Result<(), Refusal> {
    match (placement, players) {
        (Some(placement), Some(players)) if placement > players => {
            Err(Refusal::PlacementPastPlayers { placement, players })
        }
        _ => Ok(()),
    }
}

/// A best-of the rules allow.
///
/// # Errors
/// [`Refusal::InvalidBestOf`] for anything but 1 or 3.
pub fn check_best_of(best_of: u8) -> Result<u8, Refusal> {
    if matches!(best_of, 1 | 3) {
        Ok(best_of)
    } else {
        Err(Refusal::InvalidBestOf)
    }
}

/// Checks that game `game_no` can be changed in `round`.
///
/// # Errors
/// [`Refusal::ByeHasNoGames`] or [`Refusal::NoSuchGame`].
pub fn check_game(round: &Round, game_no: u8) -> Result<(), Refusal> {
    if round.kind == Kind::Bye {
        return Err(Refusal::ByeHasNoGames);
    }
    if (1..=round.best_of).contains(&game_no) {
        Ok(())
    } else {
        Err(Refusal::NoSuchGame {
            game_no,
            best_of: round.best_of,
        })
    }
}
