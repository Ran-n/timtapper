/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.262417
+ Revised: 	2026/12/21 13:49:41.262417
*/

//! The player's registered deck for an event (`event/deck/{event}`) and the leader in its recipe
//! (`deck/recipe`).

use serde::Deserialize;

use super::fields::or_default;

/// The deck the player registered for an event (events with deck registration: Regionals and up).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RegisteredDeck {
    /// The code that names the deck's recipe on TCG+ (`deck/recipe?url_code=…`).
    pub url_code: String,
    /// The deck's name as the player gave it.
    #[serde(default)]
    pub deck_name: Option<String>,
}

#[derive(Deserialize)]
struct DeckAnswer {
    #[serde(default, deserialize_with = "or_default")]
    registered_deck: Option<RegisteredDeck>,
}

#[derive(Deserialize)]
struct RecipeAnswer {
    #[serde(default, deserialize_with = "or_default")]
    extra_deck: ExtraDeck,
}

/// The extra deck holds the leader: one card as an object, or a list of cards.
#[derive(Default, Deserialize)]
#[serde(untagged)]
enum ExtraDeck {
    One(DeckCard),
    Many(Vec<DeckCard>),
    #[default]
    None,
}

#[derive(Deserialize)]
struct DeckCard {
    #[serde(default)]
    card_number: Option<String>,
    #[serde(default, rename = "type")]
    kind: Option<String>,
}

impl RegisteredDeck {
    /// The deck registered, or `None` when the player registered none for the event.
    pub(crate) fn from_answer(value: serde_json::Value) -> Result<Option<Self>, serde_json::Error> {
        let answer: DeckAnswer = serde_json::from_value(value)?;
        Ok(answer.registered_deck)
    }
}

impl ExtraDeck {
    fn cards(self) -> Vec<DeckCard> {
        match self {
            Self::One(card) => vec![card],
            Self::Many(cards) => cards,
            Self::None => Vec::new(),
        }
    }
}

/// The leader's card number in a recipe (`success` of `deck/recipe`), or `None` when the recipe has no leader.
/// A leader without its card number is refused: the deck's leader is then not known.
pub(crate) fn leader_card(value: serde_json::Value) -> Result<Option<String>, serde_json::Error> {
    let answer: RecipeAnswer = serde_json::from_value(value)?;
    let leader = answer
        .extra_deck
        .cards()
        .into_iter()
        .find(|card| card.kind.as_deref() == Some("Leader"));
    match leader {
        None => Ok(None),
        Some(DeckCard {
            card_number: Some(number),
            ..
        }) => Ok(Some(number)),
        Some(_) => Err(serde::de::Error::custom("a leader without its card number")),
    }
}
