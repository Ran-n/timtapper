/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.466402
+ Revised: 	2026/12/21 14:27:55.488005
*/

//! What every card shares: the header (the app's mark, the wordmark, the title and subtitle, and on a stats card
//! narrowed to one leader that leader's portrait), the footer, and a leader's portrait with its name.

use std::sync::OnceLock;

use image::RgbaImage;

use crate::{
    CardLeader, Context,
    canvas::Canvas,
    glyphs::Anchor,
    palette::{ACCENT, DIM, FG, HEIGHT, PAD, WIDTH},
    pieces::portrait,
    text::{self, Sizes, Weight},
};

/// The card's width as a coordinate.
#[expect(clippy::cast_precision_loss, reason = "1080 is exact in an f32")]
pub(crate) const W: f32 = WIDTH as f32;
/// The card's height as a coordinate.
#[expect(clippy::cast_precision_loss, reason = "1350 is exact in an f32")]
pub(crate) const H: f32 = HEIGHT as f32;
/// The room between a portrait and the name beside it.
pub(crate) const PORTRAIT_GAP: f32 = 20.0;

static LOGO_MARK: &[u8] = include_bytes!("../../../../assets/logo_mark.png");
const LOGO_SIZE: f32 = 52.0;
const TITLE: Sizes = Sizes {
    largest: 64.0,
    smallest: 44.0,
};
/// Line pitch as a multiple of the size: 92 px at 64, where the subtitle always sat.
const TITLE_LEADING: f32 = 1.44;
const SUBTITLE: Sizes = Sizes {
    largest: 32.0,
    smallest: 24.0,
};
const SUBTITLE_LINE: f32 = 44.0;
/// The own leader's portrait in a stats card's header: from the wordmark's top to the subtitle's foot.
const HEADER_PORTRAIT: f32 = 172.0;
const HEADER_PORTRAIT_Y: f32 = 54.0;

/// The app's mark, decoded once.
fn logo() -> &'static RgbaImage {
    static LOGO: OnceLock<RgbaImage> = OnceLock::new();
    LOGO.get_or_init(|| {
        image::load_from_memory(LOGO_MARK)
            .unwrap_or_else(|e| panic!("the bundled mark is a PNG: {e}"))
            .to_rgba8()
    })
}

/// Logo, title and subtitle; with `own` (stats narrowed to the one leader you played) its framed portrait sits top
/// right and the texts keep clear of it. A long title shrinks, then wraps, and pushes everything below it down.
/// Returns the y the card's body starts at.
pub(crate) fn header(canvas: &mut Canvas, (title, subtitle): (&str, &str), own: Option<&CardLeader>) -> f32 {
    canvas.paste(logo(), (PAD, 72.0 - LOGO_SIZE / 2.0), (52, None));
    let wordmark = (PAD + LOGO_SIZE + 12.0, 58.0);
    canvas.text(
        wordmark,
        "TIMTAPPER",
        ((Weight::ExtraBold, 28.0), (ACCENT, Anchor::LeftTop)),
    );
    let mut room = W - 2.0 * PAD;
    if let Some(own) = own {
        portrait(
            canvas,
            (W - PAD - HEADER_PORTRAIT, HEADER_PORTRAIT_Y),
            HEADER_PORTRAIT,
            Some(own),
        );
        room -= HEADER_PORTRAIT + PORTRAIT_GAP;
    }
    let mut y = 100.0;
    let (size, lines) = text::wrap(title, Weight::ExtraBold, TITLE, (room, 2));
    for line in &lines {
        canvas.text((PAD, y), line, ((Weight::ExtraBold, size), (FG, Anchor::LeftTop)));
        y += (size * TITLE_LEADING).round();
    }
    let (size, lines) = text::wrap(subtitle, Weight::Regular, SUBTITLE, (room, 2));
    for (line, at) in lines
        .iter()
        .zip(std::iter::successors(Some(y), |y| Some(y + SUBTITLE_LINE)))
    {
        canvas.text((PAD, at), line, ((Weight::Regular, size), (DIM, Anchor::LeftTop)));
    }
    y + count(lines.len() - 1) * SUBTITLE_LINE + 68.0
}

/// Where a shared image came from, along the bottom.
pub(crate) fn footer(canvas: &mut Canvas, ctx: &Context<'_>) {
    let line = ctx.t("Tracked with timtapper · One Piece TCG");
    canvas.text(
        (W / 2.0, H - 48.0),
        &line,
        ((Weight::Regular, 24.0), (DIM, Anchor::Centre)),
    );
}

/// A leader beside its name, as [`leader_line`] draws it.
pub(crate) struct Line<'a> {
    /// The leader; `None` draws an empty tile and the `placeholder` in its place.
    pub leader: Option<&'a CardLeader>,
    /// The name's largest size.
    pub size: f32,
    /// The room for portrait and name together.
    pub max_w: f32,
    /// The portrait's side.
    pub side: f32,
    /// What a missing leader is called (translated): "Unknown leader", or "Leader to fill" for a round still to pick.
    pub placeholder: String,
}

/// Where [`leader_line`] put the name.
pub(crate) struct Placed {
    /// Where the name starts.
    pub x: f32,
    /// The lowest the name reaches, so text under it can keep clear.
    pub bottom: f32,
}

/// The framed portrait and name, vertically centred on `y`. A long name shrinks (to 3/5 of its size), then wraps
/// between words onto lines centred on `y`; it is never cut.
pub(crate) fn leader_line(canvas: &mut Canvas, (x, y): (f32, f32), line: &Line<'_>) -> Placed {
    portrait(canvas, (x, y - (line.side / 2.0).floor()), line.side, line.leader);
    let name_x = x + line.side + PORTRAIT_GAP;
    let name = line.leader.map_or_else(|| line.placeholder.clone(), |l| l.name.clone());
    let room = line.max_w - line.side - PORTRAIT_GAP;
    let sizes = Sizes {
        largest: line.size,
        smallest: (line.size * 3.0 / 5.0).floor(),
    };
    let (size, lines) = text::wrap(&name, Weight::SemiBold, sizes, (room, 2));
    let pitch = (size * NAME_LEADING).round();
    let mut at = y - count(lines.len() - 1) * pitch / 2.0;
    for text in &lines {
        canvas.text((name_x, at), text, ((Weight::SemiBold, size), (FG, Anchor::LeftMiddle)));
        at += pitch;
    }
    Placed {
        x: name_x,
        bottom: at - pitch + (size * 0.6).round(),
    }
}

/// A wrapped leader name's line pitch as a multiple of its size.
const NAME_LEADING: f32 = 1.2;

/// A count as a coordinate.
pub(crate) fn count(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}
