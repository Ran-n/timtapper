/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 21:25:55.974119
+ Revised: 	2026/12/15 11:36:57.516926
*/

//! What TCG+ answers, as its website reads it (field names from the site's own script, 2026-12-13; not yet checked
//! against a signed-in answer, TODO 46). Every field the app doesn't need to tell answers apart is optional, so a
//! field TCG+ drops, renames or sends as `null` leaves a gap rather than refusing the whole answer.

use serde::{Deserialize, Deserializer};

/// How TCG+ marks a bye or an automatic loss in place of an opponent's name.
const BYE: &str = "BYE@@@";
const LOSS: &str = "LOSS@@@";

/// One of the player's events (`my/event`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EventSummary {
    /// TCG+'s event id, the one every other call takes.
    pub id: i64,
    /// The event's title.
    #[serde(default)]
    pub title: Option<String>,
    /// When it starts, as TCG+ writes it.
    #[serde(default)]
    pub start_datetime: Option<String>,
    /// The store or organiser.
    #[serde(default)]
    pub organizer_name: Option<String>,
}

/// The round being played (`pairing/{event}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pairing {
    /// The round's number.
    pub round_no: Option<u32>,
    /// The table, as TCG+ names it (a number or a label).
    pub table: Option<String>,
    /// Who the player faces: a name, or a bye or loss TCG+ gave.
    pub opponent: Opponent,
    /// Whether a result is in.
    pub has_result: bool,
    /// Games won and lost in this match, once reported.
    pub games: Option<(u32, u32)>,
}

/// Who a round was against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opponent {
    /// A player, by the name TCG+ shows.
    Player(String),
    /// A bye.
    Bye,
    /// An automatic loss (TCG+'s `LOSS@@@`).
    Loss,
    /// Not shown.
    Unknown,
}

impl Opponent {
    /// The opponent TCG+ names `name` (`BYE@@@…`, `LOSS@@@…` or a player's name).
    #[must_use]
    pub fn from_name(name: Option<&str>) -> Self {
        match name.map(str::trim) {
            None | Some("") => Self::Unknown,
            Some(n) if n.starts_with(BYE) => Self::Bye,
            Some(n) if n.starts_with(LOSS) => Self::Loss,
            Some(n) => Self::Player(n.to_owned()),
        }
    }
}

#[derive(Deserialize)]
struct PairingAnswer {
    #[serde(default, deserialize_with = "or_default")]
    r#match: PairingMatch,
    #[serde(default)]
    opponent_name: Option<String>,
    #[serde(default)]
    your_win_count: Option<u32>,
    #[serde(default)]
    opponent_win_count: Option<u32>,
}

#[derive(Default, Deserialize)]
struct PairingMatch {
    #[serde(default)]
    round_no: Option<u32>,
    #[serde(default, deserialize_with = "text_or_number")]
    table_no: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    has_result: bool,
}

impl Pairing {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let answer: PairingAnswer = serde_json::from_value(value)?;
        Ok(Self {
            round_no: answer.r#match.round_no,
            table: answer.r#match.table_no,
            opponent: Opponent::from_name(answer.opponent_name.as_deref()),
            has_result: answer.r#match.has_result,
            games: answer.your_win_count.zip(answer.opponent_win_count),
        })
    }
}

/// One of the player's rounds in an event (`event/{event}/history`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRound {
    /// The round's number.
    pub round_no: Option<u32>,
    /// The table.
    pub table: Option<String>,
    /// Who it was against.
    pub opponent: Opponent,
    /// Whether the player won it; `None` while it has no result.
    pub won: Option<bool>,
    /// Games won, lost and drawn.
    pub games: (u32, u32, u32),
}

#[derive(Deserialize)]
struct HistoryAnswer {
    #[serde(default, deserialize_with = "or_default")]
    rounds: Vec<HistoryRoundAnswer>,
}

#[derive(Deserialize)]
struct HistoryRoundAnswer {
    #[serde(default)]
    round_no: Option<u32>,
    #[serde(default, deserialize_with = "text_or_number")]
    table_no: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    opponent_users: Vec<PlayerAnswer>,
    #[serde(default)]
    is_win: Option<bool>,
    #[serde(default, deserialize_with = "or_default")]
    is_by_win: bool,
    #[serde(default, deserialize_with = "or_default")]
    win_count: u32,
    #[serde(default, deserialize_with = "or_default")]
    lose_count: u32,
    #[serde(default, deserialize_with = "or_default")]
    draw_count: u32,
}

#[derive(Deserialize)]
struct PlayerAnswer {
    #[serde(default)]
    player_name: Option<String>,
}

impl HistoryRound {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Vec<Self>, serde_json::Error> {
        let answer: HistoryAnswer = serde_json::from_value(value)?;
        Ok(answer.rounds.into_iter().map(Self::from_round).collect())
    }

    fn from_round(round: HistoryRoundAnswer) -> Self {
        let opponent = if round.is_by_win {
            Opponent::Bye
        } else {
            Opponent::from_name(round.opponent_users.first().and_then(|p| p.player_name.as_deref()))
        };
        Self {
            round_no: round.round_no,
            table: round.table_no,
            opponent,
            won: if round.is_by_win { Some(true) } else { round.is_win },
            games: (round.win_count, round.lose_count, round.draw_count),
        }
    }
}

/// A row of an event's standings (`event/{event}/standing`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// The place.
    pub rank: Option<u32>,
    /// The player's name as TCG+ shows it.
    pub player: Option<String>,
}

#[derive(Deserialize)]
struct StandingAnswer {
    /// Optional like every field the app doesn't need to tell answers apart: without it there are no standings.
    #[serde(default)]
    event: Option<StandingEvent>,
}

#[derive(Deserialize)]
struct StandingEvent {
    #[serde(default, deserialize_with = "or_default")]
    rankings: Vec<StandingRow>,
}

#[derive(Deserialize)]
struct StandingRow {
    #[serde(default)]
    rank: Option<u32>,
    #[serde(default)]
    player_name: Option<String>,
}

impl Standing {
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Vec<Self>, serde_json::Error> {
        let answer: StandingAnswer = serde_json::from_value(value)?;
        Ok(answer
            .event
            .map(|event| event.rankings)
            .unwrap_or_default()
            .into_iter()
            .map(|r| Self {
                rank: r.rank,
                player: r.player_name,
            })
            .collect())
    }
}

/// A field TCG+ sends as a number or as text, read as text.
fn text_or_number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Ok(match Option::<serde_json::Value>::deserialize(deserializer)? {
        Some(serde_json::Value::String(text)) => Some(text),
        Some(serde_json::Value::Number(number)) => Some(number.to_string()),
        _ => None,
    })
}

/// A field TCG+ may send as `null`, read as its default then, like a missing one.
fn or_default<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(deserializer: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
