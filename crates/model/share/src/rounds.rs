/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.524072
+ Revised: 	2026/12/21 14:39:27.232261
*/

//! An event card's rounds, each in a panel laid out as the app's round row: the round number, the opponent, and
//! every game's badges in the app's columns (who chose the turn order, 1st or 2nd, the result).

use timtapper_events::{GameResult, Kind, Round};

use crate::{
    Context,
    canvas::Canvas,
    glyphs::Anchor,
    header::{Line, PORTRAIT_GAP, W, count, leader_line},
    palette::{ACCENT, BG, DIM, FG, PAD, PANEL, PANEL_HI},
    pieces::{Pill, bye_portrait, chip, die, keycap, pill, result_color},
    text::Weight,
};

/// The columns every game's badges sit in, right to left: result, turn order, who chose it.
const RESULT_X: f32 = W - PAD - 70.0;
const TURN_X: f32 = W - PAD - 150.0;
const CHOOSER_X: f32 = W - PAD - 228.0;
/// The smallest row a bye's second line ("Automatic win") fits in.
const TWO_LINES: f32 = 72.0;

/// A round's height: one row, plus a line per game for a best of 3 (its games are listed under it).
pub(crate) fn round_height(r: &Round, row_h: f32) -> f32 {
    if r.best_of == 3 && r.kind != Kind::Bye {
        row_h + 3.0 * game_line_h(row_h)
    } else {
        row_h
    }
}

fn game_line_h(row_h: f32) -> f32 {
    (row_h * 0.66).round().max(44.0)
}

/// Draws `r` with its top at `y` in rows `row_h` tall; returns its height.
pub(crate) fn draw_round(canvas: &mut Canvas, r: &Round, (y, row_h): (f32, f32), ctx: &Context<'_>) -> f32 {
    let height = round_height(r, row_h);
    canvas.rounded((PAD, y + 4.0, W - PAD, y + height - 4.0), 18.0, PANEL);
    let cy = y + (row_h / 2.0).floor();
    round_number(canvas, r, cy, ctx);
    let side = (row_h - 16.0).min(60.0);
    // the row's pill shrinks with it, so a pill never sticks out of its panel when rows are at their smallest
    let pill_size = (row_h - 30.0).min(30.0);
    if r.kind == Kind::Bye {
        bye(canvas, (cy, row_h), side, ctx);
        result_pill(canvas, (RESULT_X, cy), (Some(GameResult::Win), "W"), pill_size);
        return height;
    }
    let line = Line {
        placeholder: if r.opponent.is_none() {
            ctx.t("Leader to fill")
        } else {
            ctx.t("Unknown leader")
        },
        leader: ctx.leader(r.opponent.as_ref()),
        size: 32.0,
        max_w: 520.0,
        side,
    };
    leader_line(canvas, (PAD + 100.0, cy), &line);
    if r.best_of == 1 {
        game_badges(canvas, (r, 1), (cy, row_h, pill_size), ctx);
    } else {
        best_of_three(canvas, r, (y, row_h), ctx);
    }
    height
}

/// A best of 3: the score on the top line, then each game on its own line under it.
fn best_of_three(canvas: &mut Canvas, r: &Round, (y, row_h): (f32, f32), ctx: &Context<'_>) {
    let cy = y + (row_h / 2.0).floor();
    let pill_size = (row_h - 30.0).min(30.0);
    result_pill(
        canvas,
        (RESULT_X, cy),
        (r.result(), &format!("{}-{}", r.wins(), r.losses())),
        pill_size,
    );
    let game_h = game_line_h(row_h);
    for n in 1..=r.best_of {
        let line_cy = y + row_h + count(usize::from(n - 1)) * game_h + (game_h / 2.0).floor() - 4.0;
        let label = ctx.tf("Game {n}", &[("n", &n.to_string())]);
        canvas.text(
            (PAD + 100.0, line_cy),
            &label,
            ((Weight::SemiBold, 24.0), (DIM, Anchor::LeftMiddle)),
        );
        game_badges(canvas, (r, n), (line_cy, game_h, 24.0), ctx);
    }
}

/// The round number always; a top-cut round carries "TC" under it, as in the app.
fn round_number(canvas: &mut Canvas, r: &Round, cy: f32, ctx: &Context<'_>) {
    let top_cut = r.kind == Kind::TopCut;
    let (at, fill) = if top_cut { (cy - 12.0, ACCENT) } else { (cy, DIM) };
    let number = format!("R{}", r.round_no);
    canvas.text(
        (PAD + 28.0, at),
        &number,
        ((Weight::SemiBold, 28.0), (fill, Anchor::LeftMiddle)),
    );
    if top_cut {
        let tc = ctx.t("TC");
        canvas.text(
            (PAD + 28.0, cy + 18.0),
            &tc,
            ((Weight::SemiBold, 20.0), (ACCENT, Anchor::LeftMiddle)),
        );
    }
}

/// The jester and "Bye", with "Automatic win" under it while the row has room for two lines.
fn bye(canvas: &mut Canvas, (cy, row_h): (f32, f32), side: f32, ctx: &Context<'_>) {
    bye_portrait(canvas, (PAD + 100.0, cy - (side / 2.0).floor()), side);
    let name_x = PAD + 100.0 + side + PORTRAIT_GAP;
    let two_lines = row_h >= TWO_LINES;
    let bye = ctx.t("Bye");
    let bye_y = if two_lines { cy - 14.0 } else { cy };
    canvas.text(
        (name_x, bye_y),
        &bye,
        ((Weight::SemiBold, 32.0), (FG, Anchor::LeftMiddle)),
    );
    if two_lines {
        let auto = ctx.t("Automatic win");
        canvas.text(
            (name_x, cy + 20.0),
            &auto,
            ((Weight::Regular, 24.0), (DIM, Anchor::LeftMiddle)),
        );
    }
}

/// One game in the app's columns, read left to right: who chose the turn order (the die in Swiss game 1, else
/// You / Opp), 1st/2nd, W/L. A best of 1's row and each game line of a best of 3 share these columns.
fn game_badges(canvas: &mut Canvas, (r, n): (&Round, u8), (cy, h, size): (f32, f32, f32), ctx: &Context<'_>) {
    let game = r.game(n);
    if let Some(chose) = r.chose_turn(n) {
        if r.die_decided(n) {
            let roll = if chose { GameResult::Win } else { GameResult::Loss };
            die(canvas, (CHOOSER_X, cy), (h - 24.0).min(42.0), roll);
        } else {
            let (label, fg) = if chose {
                (ctx.t("You"), ACCENT)
            } else {
                (ctx.t("Opp"), DIM)
            };
            chip(canvas, (CHOOSER_X, cy), (&label, fg), (h - 16.0).min(40.0));
        }
    }
    if let Some(first) = game.went_first {
        keycap(canvas, (TURN_X, cy), if first { 1 } else { 2 }, (h - 22.0).min(38.0));
    }
    let label = game.result.map_or("…", GameResult::letter);
    result_pill(canvas, (RESULT_X, cy), (game.result, label), size);
}

/// A result's pill: green or red with the label knocked out; neutral while undecided.
pub(crate) fn result_pill(canvas: &mut Canvas, at: (f32, f32), (result, label): (Option<GameResult>, &str), size: f32) {
    let (fill, fg) = result.map_or((PANEL_HI, DIM), |r| (result_color(r), BG));
    let shape = Pill {
        label,
        fill,
        fg,
        size,
        min_w: (size * 2.4).round(),
    };
    pill(canvas, at, &shape);
}
