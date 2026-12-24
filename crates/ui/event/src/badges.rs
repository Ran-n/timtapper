/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:56.542269
+ Revised: 	2026/12/25 00:04:28.663168
*/

//! A game's badges on a round row (the Python app's (1.5.0) `ui/event_view.py`'s `_game_badges`, `_cycler`,
//! `_indicators`, `_game_lines`): who chose the turn order (the die in a Swiss round's first game), the turn order and
//! the result, each stepping its value on a tap without opening or closing the row. A best of 3 shows its score up top
//! and its games on the lines below; a bye, its automatic win.

use dioxus::prelude::*;
use timtapper_events::{GameChange, GameResult, Round};
use timtapper_i18n::fill;
use timtapper_ui_shared::{ChooserBadge, DieBadge, ResultBadge, ScoreBadge, TurnBadge, use_appearance};

use crate::{
    cycles::next_in,
    edits::Edits,
    tcg::{Provenance, TcgTag, game_result},
};

/// What a result badge steps through, back to unknown.
pub const RESULT_CYCLE: [Option<GameResult>; 3] = [None, Some(GameResult::Win), Some(GameResult::Loss)];
/// What a yes/no badge steps through, back to unknown.
pub const TRISTATE_CYCLE: [Option<bool>; 3] = [None, Some(true), Some(false)];

/// A badge that saves its next value on a tap; the tap never reaches the row. `said` is the value it shows, in words
/// (none while unknown).
#[component]
fn Cycler(children: Element, tip: String, said: Option<String>, testid: String, on_tap: EventHandler<()>) -> Element {
    // the name replaces what the badge draws for a screen reader, so it starts with the value shown
    let name = said.map_or_else(|| tip.clone(), |value| format!("{value} · {tip}"));
    rsx! {
        button {
            class: "cycler",
            title: "{tip}",
            // the title is a tooltip only: a screen reader needs the full name the badge's tap does
            "aria-label": "{name}",
            "data-testid": "{testid}",
            onclick: move |e| {
                e.stop_propagation();
                on_tap.call(());
            },
            {children}
        }
    }
}

/// The turn-order choice a tap saves for `game_no`: the next value after the noted one whose shown value differs from
/// the one shown now. With no note the rules' answer is shown, so a step to "no note" that shows the same is passed
/// over: a tap always changes what the badge shows.
fn next_chooser(round: &Round, game_no: u8) -> Option<bool> {
    let shown = round.chose_turn(game_no);
    let rule = round.rule_chose_turn(game_no);
    let mut next = round.game(game_no).chose_turn;
    for _ in TRISTATE_CYCLE {
        next = next_in(next, &TRISTATE_CYCLE);
        if next.or(rule) != shown {
            break;
        }
    }
    next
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
    let chose = next_chooser(&round, game_no);
    let went = next_in(game.went_first, &TRISTATE_CYCLE);
    let result = next_in(game.result, &RESULT_CYCLE);
    // a game with no result yet has nothing from TCG+ to tag
    let result_tag = if game.result.is_some() {
        game_result(&round, game_no)
    } else {
        Provenance::Own
    };
    let chooser_tip = if round.chose_by_rule(game_no) {
        tr("Who chose the turn order: the previous game's loser — tap to change")
    } else {
        tr("Who chose the turn order — tap to change")
    };
    rsx! {
        if round.die_decided(game_no) {
            Cycler { tip: tr("Die roll — tap to change"), testid: "{tag}die-cycle",
                said: game.chose_turn.map(|won| if won { tr("Won die roll") } else { tr("Lost die roll") }),
                on_tap: move |()| save(&e1, GameChange { chose_turn: Some(chose), ..GameChange::default() }),
                DieBadge { won: game.chose_turn }
            }
        } else {
            Cycler { tip: chooser_tip, testid: "{tag}chooser-cycle",
                said: round.chose_turn(game_no).map(|you| if you { tr("You") } else { tr("Opponent") }),
                on_tap: move |()| save(&e1, GameChange { chose_turn: Some(chose), ..GameChange::default() }),
                ChooserBadge { chose: round.chose_turn(game_no), you: tr("You"), them: tr("Opp") }
            }
        }
        Cycler { tip: tr("Turn order — tap to change"), testid: "{tag}turn-cycle",
            said: game.went_first.map(|first| if first { tr("Went 1st") } else { tr("Went 2nd") }),
            on_tap: move |()| save(&e2, GameChange { went_first: Some(went), ..GameChange::default() }),
            TurnBadge { went_first: game.went_first, first: tr("1st"), second: tr("2nd") }
        }
        Cycler { tip: tr("Result — tap to change"), testid: "{tag}result-cycle",
            said: game.result.map(|r| if r == GameResult::Win { tr("Win") } else { tr("Loss") }),
            on_tap: move |()| save(&e3, GameChange { result: Some(result), ..GameChange::default() }),
            ResultBadge { result: game.result }
        }
        TcgTag { provenance: result_tag }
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

#[cfg(test)]
mod tests {
    use timtapper_events::{Game, GameResult, Kind, Round};

    use super::next_chooser;

    /// A Swiss round whose game 1 has `result` and whose game 2 has the note `chose` (none when `None`).
    fn after_game_one(result: Option<GameResult>, chose: Option<bool>) -> Round {
        Round {
            source: timtapper_events::Source::Manual,
            table_no: None,
            opponent_name: None,
            opponent_member: None,
            user_set: std::collections::BTreeSet::default(),
            round_no: 1,
            kind: Kind::Swiss,
            opponent: None,
            best_of: 3,
            notes: String::new(),
            games: vec![
                Game {
                    game_no: 1,
                    result,
                    ..Game::default()
                },
                Game {
                    game_no: 2,
                    chose_turn: chose,
                    ..Game::default()
                },
            ],
        }
    }

    #[test]
    fn a_tap_after_a_lost_game_one_changes_the_shown_chooser() {
        // the rule shows "you" (you lost game 1, so you chose game 2); the tap shows "them"
        assert_eq!(
            next_chooser(&after_game_one(Some(GameResult::Loss), None), 2),
            Some(false)
        );
    }

    #[test]
    fn a_tap_after_a_won_game_one_changes_the_shown_chooser() {
        // the rule shows "them" and a note of "them" shows the same: the tap skips "no note" and shows "you"
        assert_eq!(
            next_chooser(&after_game_one(Some(GameResult::Win), Some(false)), 2),
            Some(true)
        );
    }

    #[test]
    fn a_game_with_no_rule_steps_from_unknown_to_you() {
        assert_eq!(next_chooser(&after_game_one(None, None), 2), Some(true));
    }
}
