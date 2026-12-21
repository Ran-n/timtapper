/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.585773
+ Revised: 	2026/12/21 14:27:55.371226
*/

//! The event card: the event's name, type and date, the leader you played with your record, where you finished,
//! and every round with its opponent and each game's badges.

use timtapper_events::{Event, Record};
use timtapper_i18n::bracket_label;
use timtapper_stats::percent;

use crate::{
    Context, RenderError,
    canvas::Canvas,
    glyphs::Anchor,
    header::{H, Line, W, footer, header, leader_line},
    palette::{ACCENT, DIM, FG, PAD, PANEL, PANEL_HI},
    rounds::{draw_round, round_height},
    text::{self, Sizes, Weight},
};

const STANDING_H: f32 = 110.0;
/// Big numbers: as large as fits, never smaller than this.
pub(crate) const BIG: Sizes = Sizes {
    largest: 120.0,
    smallest: 40.0,
};

/// `event`'s card as PNG bytes; `type_label` is its type in the reader's language.
///
/// # Errors
/// [`RenderError`] when the canvas can't be allocated or encoded.
pub fn event_card(event: &Event, type_label: &str, ctx: &Context<'_>) -> Result<Vec<u8>, RenderError> {
    let mut canvas = Canvas::new()?;
    let mut y = header(
        &mut canvas,
        (&event.name, &format!("{type_label} · {}", event.date)),
        None,
    );
    playing_panel(&mut canvas, y, event, ctx);
    y += 250.0;
    if event.placement.is_some() || event.players.is_some() || event.dropped {
        y = standing_band(&mut canvas, y, event, ctx);
    }
    rounds(&mut canvas, y + 20.0, event, ctx);
    footer(&mut canvas, ctx);
    canvas.png()
}

/// The leader you played, its code, and the record beside it.
fn playing_panel(canvas: &mut Canvas, y: f32, event: &Event, ctx: &Context<'_>) {
    canvas.rounded((PAD, y, W - PAD, y + 230.0), 28.0, PANEL);
    let playing = ctx.t("Playing");
    canvas.text(
        (PAD + 40.0, y + 36.0),
        &playing,
        ((Weight::Regular, 28.0), (DIM, Anchor::LeftTop)),
    );
    let own = ctx.leader(event.leader.as_ref());
    let line = Line {
        placeholder: ctx.t("Unknown leader"),
        leader: own,
        size: 44.0,
        max_w: 520.0,
        side: 96.0,
    };
    let name = leader_line(canvas, (PAD + 40.0, y + 130.0), &line);
    // the stand-in's code means nothing to a reader
    if let Some(own) = own.filter(|l| l.code != timtapper_events::STAND_IN_CODE) {
        let code_y = (y + 176.0).max(name.bottom + 6.0);
        canvas.text(
            (name.x, code_y),
            &own.code,
            ((Weight::Regular, 26.0), (DIM, Anchor::LeftTop)),
        );
    }
    record_block(
        canvas,
        (W - PAD - 40.0, y + 20.0),
        (event.record(), event.games_record()),
        ctx,
    );
}

/// Match record and win rate; the game record too once a best of 3 makes it differ.
fn record_block(canvas: &mut Canvas, (x_right, y): (f32, f32), (rec, games): (Record, Record), ctx: &Context<'_>) {
    let label = rec.label();
    let size = text::fit(&label, Weight::ExtraBold, BIG, 400.0);
    canvas.text(
        (x_right, y + (120.0 - size)),
        &label,
        ((Weight::ExtraBold, size), (FG, Anchor::RightTop)),
    );
    let mut line = ctx.tf("{rate} win rate", &[("rate", &percent(rec.win_rate()))]);
    if games != rec {
        line = format!("{line} · {}", ctx.tf("games {record}", &[("record", &games.label())]));
    }
    // on the leader code's baseline (the panel's last line), so it keeps the panel's padding below it
    canvas.text(
        (x_right, y + 183.0),
        &line,
        ((Weight::Regular, 32.0), (DIM, Anchor::RightBaseline)),
    );
}

/// Where you finished, big and gold in a band of its own, with its bracket ("Top 4", "Dropped") at the right end.
/// Returns the y below it.
fn standing_band(canvas: &mut Canvas, y: f32, event: &Event, ctx: &Context<'_>) -> f32 {
    canvas.rounded((PAD, y, W - PAD, y + STANDING_H), 28.0, PANEL_HI);
    let cy = y + (STANDING_H / 2.0).floor();
    let mut x = PAD + 40.0;
    let players = event.players.map(|p| p.to_string());
    let rest = match (event.placement, &players) {
        (Some(place), _) => {
            let at = (Weight::ExtraBold, 64.0);
            x += canvas
                .text((x, cy), &format!("#{place}"), (at, (ACCENT, Anchor::LeftMiddle)))
                .floor()
                + 20.0;
            players.map_or_else(
                || ctx.t("place"),
                |p| ctx.tf("of {players} players", &[("players", &p)]),
            )
        }
        (None, Some(p)) => ctx.tf("{players} players", &[("players", p)]),
        (None, None) => String::new(),
    };
    let fill = if event.placement.is_none() { FG } else { DIM };
    canvas.text(
        (x, cy + 4.0),
        &rest,
        ((Weight::SemiBold, 34.0), (fill, Anchor::LeftMiddle)),
    );
    if let Some(bracket) = bracket_label(ctx.tr, event) {
        let at = (W - PAD - 40.0, cy + 4.0);
        canvas.text(
            at,
            &bracket.to_uppercase(),
            ((Weight::ExtraBold, 34.0), (ACCENT, Anchor::RightMiddle)),
        );
    }
    y + STANDING_H
}

/// The tallest rows that fit every round; at the smallest, as many as fit and a "+n more" line.
fn rounds(canvas: &mut Canvas, mut y: f32, event: &Event, ctx: &Context<'_>) {
    let rounds = &event.rounds;
    let avail = H - 110.0 - y;
    let total = |row_h: f32| rounds.iter().map(|r| round_height(r, row_h)).sum::<f32>();
    let row_h = (0..9u8)
        .map(|i| 84.0 - 4.0 * f32::from(i))
        .find(|h| total(*h) <= avail)
        .unwrap_or(52.0);
    let mut shown = rounds.len();
    if total(row_h) > avail {
        // as many as fit with a row's room left for the "+n more" line
        let mut used = 0.0;
        shown = rounds
            .iter()
            .take_while(|r| {
                used += round_height(r, row_h);
                used <= avail - row_h
            })
            .count();
    }
    for r in &rounds[..shown] {
        y += draw_round(canvas, r, (y, row_h), ctx);
    }
    let centre = (Weight::Regular, 28.0);
    if shown < rounds.len() {
        let more = ctx.tf("+{n} more", &[("n", &(rounds.len() - shown).to_string())]);
        canvas.text(
            (W / 2.0, y + (row_h / 2.0).floor()),
            &more,
            (centre, (DIM, Anchor::Centre)),
        );
    }
    if rounds.is_empty() {
        let none = ctx.t("No rounds logged yet");
        canvas.text(
            (W / 2.0, y + 80.0),
            &none,
            ((Weight::Regular, 32.0), (DIM, Anchor::Centre)),
        );
    }
}
