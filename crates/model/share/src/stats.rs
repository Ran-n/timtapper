/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.647399
+ Revised: 	2026/12/21 14:27:55.662456
*/

//! The two stats cards: the matchups (every opponent's record and win rate) and the summary (record, win rate,
//! turn order and die splits, best and worst matchups, recent form). Both show the scope they cover and, when
//! narrowed to one leader you played, that leader in the header.

use timtapper_events::{GameResult, Record};
use timtapper_stats::{Matchup, Summary, percent};

use crate::{
    CardLeader, Context, RenderError,
    canvas::{Bounds, Canvas},
    event::BIG,
    glyphs::Anchor,
    header::{H, Line, W, count, footer, header, leader_line},
    palette::{ACCENT, BG, DIM, FG, PAD, PANEL},
    pieces::{bar, result_color},
    text::{self, Weight},
};

/// What a stats card covers.
#[derive(Clone, Copy)]
pub struct StatsCard<'a> {
    /// The filters in words, e.g. "All leaders · OP16".
    pub scope: &'a str,
    /// The numbers, from `timtapper_stats::summarize`.
    pub summary: &'a Summary,
    /// The one leader these stats are narrowed to; `None` for all leaders.
    pub own: Option<&'a CardLeader>,
}

const LABEL: (Weight, f32) = (Weight::Regular, 26.0);

/// A record and its win rate, or a dash when nothing was played.
fn split_text(rec: Record) -> String {
    if rec.games() == 0 {
        "—".to_owned()
    } else {
        format!("{} · {}", rec.label(), percent(rec.win_rate()))
    }
}

/// The matchups card as PNG bytes: one row per opponent (as many as fit, then "+n more"), and your record going
/// first and second along the bottom.
///
/// # Errors
/// [`RenderError`] when the canvas can't be allocated or encoded.
pub fn matchups_card(card: &StatsCard<'_>, ms: &[Matchup], ctx: &Context<'_>) -> Result<Vec<u8>, RenderError> {
    let mut canvas = Canvas::new()?;
    let rec = card.summary.record;
    let subtitle = format!("{} · {} · {}", card.scope, rec.label(), percent(rec.win_rate()));
    let mut y = header(&mut canvas, (&ctx.t("Matchups"), &subtitle), card.own);
    canvas.text((PAD, y), &ctx.t("Opponent"), (LABEL, (DIM, Anchor::LeftTop)));
    canvas.text((W - PAD - 330.0, y), &ctx.t("W-L"), (LABEL, (DIM, Anchor::RightTop)));
    canvas.text((W - PAD, y), &ctx.t("Win %"), (LABEL, (DIM, Anchor::RightTop)));
    y += 50.0;
    let row_h = 76.0;
    let fitting = ((H - 190.0 - y) / row_h).floor();
    let shown = (0..ms.len()).take_while(|i| count(*i) < fitting).count();
    for m in &ms[..shown] {
        matchup_row(&mut canvas, (y, row_h), m, ctx);
        y += row_h;
    }
    if ms.is_empty() {
        canvas.text(
            (W / 2.0, y + 80.0),
            &ctx.t("No games logged yet"),
            ((Weight::Regular, 32.0), (DIM, Anchor::Centre)),
        );
    } else if ms.len() > shown {
        let more = ctx.tf("+{n} more", &[("n", &(ms.len() - shown).to_string())]);
        canvas.text((W / 2.0, y + 26.0), &more, (LABEL, (DIM, Anchor::Centre)));
    }
    turn_order(&mut canvas, card.summary, ctx);
    footer(&mut canvas, ctx);
    canvas.png()
}

fn matchup_row(canvas: &mut Canvas, (y, row_h): (f32, f32), m: &Matchup, ctx: &Context<'_>) {
    let cy = y + (row_h / 2.0).floor();
    canvas.rounded((PAD, y + 4.0, W - PAD, y + row_h - 4.0), 18.0, PANEL);
    let line = Line {
        placeholder: ctx.t("Unknown leader"),
        leader: ctx.leader(m.opponent.as_ref()),
        size: 30.0,
        max_w: 540.0,
        side: row_h - 18.0,
    };
    leader_line(canvas, (PAD + 20.0, cy), &line);
    let strong = (Weight::SemiBold, 30.0);
    canvas.text(
        (W - PAD - 330.0, cy),
        &m.record.label(),
        (strong, (FG, Anchor::RightMiddle)),
    );
    bar(canvas, (W - PAD - 300.0, cy - 8.0), (150.0, 16.0), m.record.win_rate());
    canvas.text(
        (W - PAD - 24.0, cy),
        &percent(m.record.win_rate()),
        (strong, (FG, Anchor::RightMiddle)),
    );
}

/// Going 1st on the left, going 2nd on the right, above the footer.
fn turn_order(canvas: &mut Canvas, summary: &Summary, ctx: &Context<'_>) {
    let fy = H - 160.0;
    let value = (Weight::SemiBold, 32.0);
    canvas.text((PAD, fy), &ctx.t("Going 1st"), (LABEL, (DIM, Anchor::LeftTop)));
    canvas.text(
        (PAD, fy + 36.0),
        &split_text(summary.first),
        (value, (FG, Anchor::LeftTop)),
    );
    canvas.text((W - PAD, fy), &ctx.t("Going 2nd"), (LABEL, (DIM, Anchor::RightTop)));
    canvas.text(
        (W - PAD, fy + 36.0),
        &split_text(summary.second),
        (value, (FG, Anchor::RightTop)),
    );
}

/// The summary card as PNG bytes.
///
/// # Errors
/// [`RenderError`] when the canvas can't be allocated or encoded.
pub fn summary_card(card: &StatsCard<'_>, ctx: &Context<'_>) -> Result<Vec<u8>, RenderError> {
    let mut canvas = Canvas::new()?;
    let summary = card.summary;
    let events = if summary.events == 1 {
        ctx.t("1 event")
    } else {
        ctx.tf("{n} events", &[("n", &summary.events.to_string())])
    };
    let subtitle = format!("{} · {events}", card.scope);
    let y = header(&mut canvas, (&ctx.t("Overall record"), &subtitle), card.own);
    record_panel(&mut canvas, y, summary, ctx);
    let y = split_tiles(&mut canvas, y + 290.0, summary, ctx);
    recent_form(&mut canvas, y, &summary.recent, ctx);
    footer(&mut canvas, ctx);
    canvas.png()
}

fn record_panel(canvas: &mut Canvas, y: f32, summary: &Summary, ctx: &Context<'_>) {
    canvas.rounded((PAD, y, W - PAD, y + 260.0), 28.0, PANEL);
    let label = (Weight::Regular, 28.0);
    canvas.text(
        (PAD + 40.0, y + 30.0),
        &ctx.t("Record"),
        (label, (DIM, Anchor::LeftTop)),
    );
    let record = summary.record.label();
    let size = text::fit(&record, Weight::ExtraBold, BIG, 500.0);
    let at = (PAD + 40.0, y + 70.0 + (120.0 - size));
    canvas.text(at, &record, ((Weight::ExtraBold, size), (FG, Anchor::LeftTop)));
    canvas.text(
        (W - PAD - 40.0, y + 30.0),
        &ctx.t("Win rate"),
        (label, (DIM, Anchor::RightTop)),
    );
    let rate = percent(summary.record.win_rate());
    canvas.text(
        (W - PAD - 40.0, y + 70.0),
        &rate,
        ((Weight::ExtraBold, 120.0), (ACCENT, Anchor::RightTop)),
    );
    if summary.games != summary.record {
        // best-of-3 rounds: the games behind the matches
        let games = ctx.tf("games {record}", &[("record", &summary.games.label())]);
        canvas.text((PAD + 40.0, y + 206.0), &games, (label, (DIM, Anchor::LeftTop)));
    }
}

/// The turn-order and die tiles, then the best and worst matchups; returns the y below them.
fn split_tiles(canvas: &mut Canvas, mut y: f32, summary: &Summary, ctx: &Context<'_>) -> f32 {
    let half = ((W - 2.0 * PAD - 24.0) / 2.0).floor();
    let rows = [
        [
            (ctx.t("Going 1st"), summary.first),
            (ctx.t("Going 2nd"), summary.second),
        ],
        [
            (ctx.t("Won the die roll"), summary.die_won),
            (ctx.t("Lost the die roll"), summary.die_lost),
        ],
    ];
    for [(left, left_rec), (right, right_rec)] in rows {
        tile(canvas, (PAD, y, PAD + half, y + 140.0), (&left, &split_text(left_rec)));
        tile(
            canvas,
            (W - PAD - half, y, W - PAD, y + 140.0),
            (&right, &split_text(right_rec)),
        );
        y += 164.0;
    }
    // tall enough for the 72 px portrait with the record under the name
    let best = ctx.t("Best matchup");
    matchup_tile(
        canvas,
        (PAD, y, PAD + half, y + 200.0),
        (&best, summary.best.as_ref()),
        ctx,
    );
    let worst = ctx.t("Worst matchup");
    matchup_tile(
        canvas,
        (W - PAD - half, y, W - PAD, y + 200.0),
        (&worst, summary.worst.as_ref()),
        ctx,
    );
    y + 228.0
}

fn tile(canvas: &mut Canvas, bounds: Bounds, (label, value): (&str, &str)) {
    let (x0, y0, _, _) = bounds;
    canvas.rounded(bounds, 24.0, PANEL);
    canvas.text((x0 + 32.0, y0 + 26.0), label, (LABEL, (DIM, Anchor::LeftTop)));
    canvas.text(
        (x0 + 32.0, y0 + 66.0),
        value,
        ((Weight::SemiBold, 38.0), (FG, Anchor::LeftTop)),
    );
}

fn matchup_tile(canvas: &mut Canvas, bounds: Bounds, (label, m): (&str, Option<&Matchup>), ctx: &Context<'_>) {
    let (x0, y0, x1, _) = bounds;
    canvas.rounded(bounds, 24.0, PANEL);
    canvas.text((x0 + 32.0, y0 + 26.0), label, (LABEL, (DIM, Anchor::LeftTop)));
    let Some(m) = m else {
        let none = ctx.t("Not enough games");
        canvas.text(
            (x0 + 32.0, y0 + 70.0),
            &none,
            ((Weight::Regular, 30.0), (DIM, Anchor::LeftTop)),
        );
        return;
    };
    let line = Line {
        placeholder: ctx.t("Unknown leader"),
        leader: ctx.leader(m.opponent.as_ref()),
        size: 30.0,
        max_w: x1 - x0 - 64.0,
        side: 72.0,
    };
    let name = leader_line(canvas, (x0 + 32.0, y0 + 110.0), &line);
    let record = format!("{} · {}", m.record.label(), percent(m.record.win_rate()));
    canvas.text(
        (name.x, (y0 + 146.0).max(name.bottom + 6.0)),
        &record,
        ((Weight::Regular, 28.0), (DIM, Anchor::LeftTop)),
    );
}

/// The last games as green and red squares, oldest first.
fn recent_form(canvas: &mut Canvas, y: f32, recent: &[GameResult], ctx: &Context<'_>) {
    canvas.text((PAD, y), &ctx.t("Recent form"), (LABEL, (DIM, Anchor::LeftTop)));
    let y = y + 48.0;
    let (size, gap) = (72.0, 14.0);
    for (i, result) in recent.iter().enumerate() {
        let x = PAD + count(i) * (size + gap);
        canvas.rounded((x, y, x + size, y + size), 16.0, result_color(*result));
        let at = (x + size / 2.0, y + size / 2.0);
        canvas.text(at, result.letter(), ((Weight::ExtraBold, 34.0), (BG, Anchor::Centre)));
    }
    if recent.is_empty() {
        canvas.text(
            (PAD, y + 20.0),
            &ctx.t("No games logged yet"),
            ((Weight::Regular, 30.0), (DIM, Anchor::LeftTop)),
        );
    }
}
