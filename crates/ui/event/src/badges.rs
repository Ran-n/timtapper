/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.542269
+ Revised: 	2026/12/15 15:01:53.237448
*/

//! A game's badges on a round row (the Python app's (1.5.0) `ui/event_view.py`'s `_game_badges`, `_cycler`,
//! `_indicators`, `_game_lines`): who chose the turn order (the die in a Swiss round's first game), the turn order and
//! the result, each stepping its value on a tap without opening or closing the row. A best of 3 shows its score up top
//! and its games on the lines below; a bye, its automatic win.

use dioxus::prelude::*;
use timtapper_events::{GameChange, GameResult, Round};
use timtapper_i18n::fill;
use timtapper_ui_shared::{ChooserBadge, DieBadge, ResultBadge, ScoreBadge, TurnBadge, use_appearance};

use crate::{cycles::next_in, edits::Edits};

/// What a result badge steps through, back to unknown.
pub const RESULT_CYCLE: [Option<GameResult>; 3] = [None, Some(GameResult::Win), Some(GameResult::Loss)];
/// What a yes/no badge steps through, back to unknown.
pub const TRISTATE_CYCLE: [Option<bool>; 3] = [None, Some(true), Some(false)];

/// A badge that saves its next value on a tap; the tap never reaches the row.
#[component]
fn Cycler(children: Element, tip: String, testid: String, on_tap: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "cycler",
            title: "{tip}",
            // the title is a tooltip only: a screen reader needs the full name the badge's tap does
            "aria-label": "{tip}",
            "data-testid": "{testid}",
            onclick: move |e| {
                e.stop_propagation();
                on_tap.call(());
            },
            {children}
        }
    }
}

/// Game `game_no`'s three badges, read left to right.
#[component]
pub fn GameBadges(round: Round, game_no: u8, edits: Edits, #[props(default)] tag: String) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let game = round.game(game_no);
    let round_no = round.round_no;
    let save = move |edits: &Edits, change: GameChange| {
        edits.game(round_no, game_no, &change);
    };
    let (e1, e2, e3) = (edits.clone(), edits.clone(), edits);
    let chose = next_in(game.chose_turn, &TRISTATE_CYCLE);
    let went = next_in(game.went_first, &TRISTATE_CYCLE);
    let result = next_in(game.result, &RESULT_CYCLE);
    let chooser_tip = if round.chose_by_rule(game_no) {
        tr("Who chose the turn order: the previous game's loser — tap to change")
    } else {
        tr("Who chose the turn order — tap to change")
    };
    rsx! {
        if round.die_decided(game_no) {
            Cycler { tip: tr("Die roll — tap to change"), testid: "{tag}die-cycle",
                on_tap: move |()| save(&e1, GameChange { chose_turn: Some(chose), ..GameChange::default() }),
                DieBadge { won: game.chose_turn }
            }
        } else {
            Cycler { tip: chooser_tip, testid: "{tag}chooser-cycle",
                on_tap: move |()| save(&e1, GameChange { chose_turn: Some(chose), ..GameChange::default() }),
                ChooserBadge { chose: round.chose_turn(game_no), you: tr("You"), them: tr("Opp") }
            }
        }
        Cycler { tip: tr("Turn order — tap to change"), testid: "{tag}turn-cycle",
            on_tap: move |()| save(&e2, GameChange { went_first: Some(went), ..GameChange::default() }),
            TurnBadge { went_first: game.went_first, first: tr("1st"), second: tr("2nd") }
        }
        Cycler { tip: tr("Result — tap to change"), testid: "{tag}result-cycle",
            on_tap: move |()| save(&e3, GameChange { result: Some(result), ..GameChange::default() }),
            ResultBadge { result: game.result }
        }
    }
}

/// The top line's right end: a best of 1's badges, a best of 3's score, or a bye's automatic win.
#[component]
pub fn Indicators(round: Round, edits: Edits) -> Element {
    if round.kind == timtapper_events::Kind::Bye {
        return rsx! { span { "data-testid": "bye-result", ResultBadge { result: GameResult::Win } } };
    }
    if round.best_of == 1 {
        return rsx! { span { class: "badges", GameBadges { round, game_no: 1, edits } } };
    }
    let (wins, losses) = (round.wins(), round.losses());
    rsx! {
        span { "data-testid": "score",
            ScoreBadge { wins: u8::try_from(wins).unwrap_or(u8::MAX), losses: u8::try_from(losses).unwrap_or(u8::MAX), result: round.result() }
        }
    }
}

/// A best of 3's games, one line each under the opponent: "Game 1" and its badges.
#[component]
pub fn GameLines(round: Round, edits: Edits) -> Element {
    let appearance = use_appearance();
    rsx! {
        for game_no in 1..=round.best_of {
            div { key: "{game_no}", class: "game-line", "data-testid": "game-{game_no}",
                span { class: "round-label" }
                span { class: "game-name", {fill(&appearance.tr("Game {n}"), &[("n", &game_no.to_string())])} }
                span { class: "grow" }
                span { class: "badges",
                    GameBadges { round: round.clone(), game_no, edits: edits.clone(), tag: "g{game_no}-" }
                }
            }
        }
    }
}
