/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.432321
+ Revised: 	2026/12/21 14:27:52.180480
*/

//! One round of a backup. Version 3 stores kind, best-of and games; versions 1 and 2 stored one game per round,
//! flagged Swiss or top cut, whose die winner chose the turn order.

use serde_json::{Map, Value};
use timtapper_events::{Game, Kind};

use crate::error::{At, BackupError};
use crate::fields::{CodeRule, Need};
use crate::{CARD_CODE_MAX, fields, is_card_code};

/// A round as the backup holds it, validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRound {
    /// Swiss, top cut or bye.
    pub kind: Kind,
    /// The opponent's leader code; `None` for a bye.
    pub opponent: Option<String>,
    /// 1 or 3 (a bye: 1).
    pub best_of: u8,
    /// The games the file holds, numbered from 1 (a bye: none).
    pub games: Vec<Game>,
    /// Free text.
    pub notes: String,
    /// Where it came from and what the person changed since (version 4; older files: typed by hand).
    pub origin: crate::RoundOrigin,
}

pub(crate) fn parse_round(value: &Value, at: At, version: u64) -> Result<BackupRound, BackupError> {
    let Value::Object(r) = value else {
        return Err(at.fail("expected an object", &[]));
    };
    let (kind, best_of, games) = if version >= 3 {
        current_shape(r, at)?
    } else {
        legacy_shape(r, at)?
    };
    // a played round may stay without its leader from version 4 on ("leader to fill")
    let need = if kind == Kind::Bye || version >= 4 {
        Need::Optional
    } else {
        Need::Required
    };
    let opponent = fields::code(
        r.get("opponent"),
        at,
        "the opponent must be a leader code",
        CodeRule {
            valid: is_card_code,
            need,
            max: CARD_CODE_MAX,
            too_long: "the opponent code is longer than {max} characters",
        },
    )?;
    if let (Kind::Bye, Some(code)) = (kind, &opponent) {
        return Err(at.fail(
            "a bye has no opponent, not {value!r}",
            &[("value!r", &format!("'{code}'"))],
        ));
    }
    let notes = fields::text(r.get("notes"), at, "the notes", Need::Optional)?;
    Ok(BackupRound {
        kind,
        opponent,
        best_of,
        games,
        notes,
        origin: crate::tcg::round_origin(r, at)?,
    })
}

type Shape = (Kind, u8, Vec<Game>);

fn current_shape(r: &Map<String, Value>, at: At) -> Result<Shape, BackupError> {
    let kind = match r.get("kind") {
        None => Kind::Swiss,
        Some(Value::String(key)) if Kind::from_key(key).is_some() => Kind::from_key(key).unwrap_or(Kind::Swiss),
        Some(other) => return Err(at.fail("unknown kind of round {value!r}", &[("value!r", &fields::shown(other))])),
    };
    let best_of = match r.get("best_of") {
        None => 1,
        Some(Value::Number(n)) if n.as_u64() == Some(1) => 1,
        Some(Value::Number(n)) if n.as_u64() == Some(3) => 3,
        Some(other) => {
            return Err(at.fail(
                "best of must be 1 or 3, not {value!r}",
                &[("value!r", &fields::shown(other))],
            ));
        }
    };
    if kind == Kind::Bye {
        return Ok((kind, 1, Vec::new()));
    }
    Ok((kind, best_of, parse_games(r.get("games"), at, best_of)?))
}

fn parse_games(value: Option<&Value>, at: At, best_of: u8) -> Result<Vec<Game>, BackupError> {
    let games = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(games)) => games,
        Some(_) => return Err(at.fail("the games are not a list", &[])),
    };
    if games.len() > usize::from(best_of) {
        return Err(at.fail(
            "more games than a best of {best_of}",
            &[("best_of", &best_of.to_string())],
        ));
    }
    (1..=best_of)
        .zip(games)
        .map(|(no, g)| {
            parse_game(
                g,
                At {
                    game: Some(no.into()),
                    ..at
                },
                no,
            )
        })
        .collect()
}

fn parse_game(value: &Value, at: At, game_no: u8) -> Result<Game, BackupError> {
    let Value::Object(g) = value else {
        return Err(at.fail("expected an object", &[]));
    };
    Ok(Game {
        game_no,
        result: fields::result(g.get("result"), at)?,
        went_first: fields::opt_bool(g.get("went_first"), at, "the turn order")?,
        chose_turn: fields::opt_bool(g.get("chose_turn"), at, "who chose the turn order")?,
    })
}

fn legacy_shape(r: &Map<String, Value>, at: At) -> Result<Shape, BackupError> {
    let top_cut = fields::opt_bool(r.get("top_cut"), at, "the top cut flag")?;
    let kind = if top_cut == Some(true) {
        Kind::TopCut
    } else {
        Kind::Swiss
    };
    let game = Game {
        game_no: 1,
        result: fields::result(r.get("result"), at)?,
        went_first: fields::opt_bool(r.get("went_first"), at, "the turn order")?,
        chose_turn: fields::opt_bool(r.get("won_die_roll"), at, "the die roll")?,
    };
    Ok((kind, 1, vec![game]))
}
