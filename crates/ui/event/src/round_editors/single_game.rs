/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 14:06:27.438270
+ Revised: 	2026/12/15 19:15:18.925833
*/

//! A best of 1's game as three toggle groups: who chose the turn order (or the die roll), the turn order and the
//! result. A segment tapped again clears its choice.

use dioxus::prelude::*;
use timtapper_events::{GameChange, GameResult, Round};
use timtapper_ui_shared::use_appearance;

use super::segmented::{Choice, Segmented, segments, tristate};
use crate::edits::Edits;

/// A best of 1's game: the die (Swiss) or who chose (top cut), the turn order and the result.
#[component]
pub(super) fn SingleGame(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let game = round.game(1);
    let round_no = round.round_no;
    let die = round.die_decided(1);
    let (chooser, chooser_testid, chooser_name) = if die {
        let won_lost = segments(&[("won", tr("Won die roll")), ("lost", tr("Lost die roll"))]);
        (won_lost, "die", tr("Die roll"))
    } else {
        let won_lost = segments(&[("won", tr("You chose turn")), ("lost", tr("They chose turn"))]);
        (won_lost, "chooser", tr("Who chose the turn"))
    };
    let save = move |edits: &Edits, change: GameChange| {
        edits.game(round_no, 1, &change);
    };
    let (e1, e2, e3) = (edits.clone(), edits.clone(), edits);
    rsx! {
        Segmented {
            choice: Choice::toggle(chooser, tristate(game.chose_turn, "won", "lost"), chooser_testid, &chooser_name),
            on_pick: move |v: Option<String>| save(&e1, GameChange { chose_turn: Some(v.map(|v| v == "won")), ..GameChange::default() }),
        }
        Segmented {
            choice: Choice::toggle(segments(&[("1", tr("Went 1st")), ("2", tr("Went 2nd"))]), tristate(game.went_first, "1", "2"), "turn", &tr("Turn order")),
            on_pick: move |v: Option<String>| save(&e2, GameChange { went_first: Some(v.map(|v| v == "1")), ..GameChange::default() }),
        }
        Segmented {
            choice: Choice::toggle(segments(&[("W", tr("Win")), ("L", tr("Loss"))]), game.result.map(|r| r.letter().to_owned()), "result", &tr("Result")),
            on_pick: move |v: Option<String>| save(&e3, GameChange { result: Some(v.as_deref().and_then(GameResult::from_letter)), ..GameChange::default() }),
        }
    }
}
