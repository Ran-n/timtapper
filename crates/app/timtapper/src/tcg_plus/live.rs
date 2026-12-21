/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.116848
+ Revised: 	2026/12/21 16:10:31.112166
*/

//! The live check's memory: per event, the last round told (or that the end was told), so a notice is posted once.
//! The check reads what the stored event and TCG+'s pairing say, and returns only what is new.

use timtapper_tcg_plus::{Opponent, Pairing};
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_tcg_plus::{LiveUpdate, PairedWith};

/// What was told last about a live event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// The round with this number was the last one told (0: none yet).
    Round(u32),
    /// The end was told.
    Ended,
}

/// The settings key of one event's live state.
fn key(event_id: i64) -> String {
    format!("{}{event_id}", timtapper_prefs::TCG_PLUS_LIVE_PREFIX)
}

/// The stored form of a state: `r<round>` or `ended`.
fn encode(seen: Seen) -> String {
    match seen {
        Seen::Round(round) => format!("r{round}"),
        Seen::Ended => "ended".to_owned(),
    }
}

/// The state a stored form reads as, `None` for anything else.
fn decode(text: &str) -> Option<Seen> {
    if text == "ended" {
        return Some(Seen::Ended);
    }
    text.strip_prefix('r')?.parse().ok().map(Seen::Round)
}

/// What was told last about `event_id` (nothing, when unset or unreadable).
#[must_use]
pub fn read(settings: &dyn SettingsStore, event_id: i64) -> Seen {
    settings
        .get(&key(event_id))
        .as_deref()
        .and_then(decode)
        .unwrap_or(Seen::Round(0))
}

/// Remembers the state; a failure is logged (the notice may then repeat at the next check).
fn write(settings: &dyn SettingsStore, event_id: i64, seen: Seen) {
    if let Err(why) = settings.set(&key(event_id), &encode(seen)) {
        tracing::error!(%why, event_id, "TCG+ live state not kept");
    }
}

/// The end, once: the placing and the players in the event (when known), as `(place, players)`.
#[must_use]
pub fn ended(settings: &dyn SettingsStore, event_id: i64, seen: Seen, finish: (u32, Option<u32>)) -> Vec<LiveUpdate> {
    if seen == Seen::Ended {
        return Vec::new();
    }
    write(settings, event_id, Seen::Ended);
    let (place, players) = finish;
    vec![LiveUpdate::Ended { place, players }]
}

/// A round paired since the last check: the round that is being played and not yet reported (a round with its result
/// in is not news).
#[must_use]
pub fn paired(settings: &dyn SettingsStore, event_id: i64, seen: Seen, pairing: &Pairing) -> Vec<LiveUpdate> {
    let Seen::Round(last) = seen else {
        return Vec::new();
    };
    let Some(round) = pairing.round_no.filter(|round| *round > last && !pairing.has_result) else {
        return Vec::new();
    };
    write(settings, event_id, Seen::Round(round));
    vec![LiveUpdate::Paired {
        round,
        table: pairing.table.clone(),
        opponent: paired_with(&pairing.opponent),
    }]
}

/// Who the player faces, as the notice says it.
fn paired_with(opponent: &Opponent) -> PairedWith {
    match opponent {
        Opponent::Player(player) => player.name.clone().map_or(PairedWith::Unknown, PairedWith::Player),
        Opponent::Bye => PairedWith::Bye,
        Opponent::Loss => PairedWith::Loss,
        Opponent::Unknown => PairedWith::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::{Seen, decode, encode};

    #[test]
    fn a_state_round_trips_through_its_stored_form() {
        for seen in [Seen::Round(0), Seen::Round(12), Seen::Ended] {
            assert_eq!(decode(&encode(seen)), Some(seen));
        }
    }

    #[test]
    fn a_state_that_is_not_one_reads_as_none() {
        assert_eq!(decode("rx"), None);
        assert_eq!(decode("3"), None);
        assert_eq!(decode(""), None);
    }
}
