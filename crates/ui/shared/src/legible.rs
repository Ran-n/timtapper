/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 00:19:20.856529
+ Revised: 	2026/12/27 14:04:04.664614
*/

//! Colours text is drawn in, made to read: each palette's secondary text and accents are moved toward its main text
//! colour just far enough to reach WCAG's 4.5:1 on every surface and on the soft fill of itself they sit on (a
//! pill, a badge); the ink on an accent fill is the page colour, or black or white
//! where that reads better. Palettes that already read are left as they are. The switch's off track and knob are a
//! boundary, not text: they are moved toward the text colour until they reach WCAG's 3:1 on every surface a switch
//! sits on ([`Scheme::boundary`]).

use crate::{
    color::{contrast, mix},
    theme::Scheme,
};

/// The least contrast text needs (WCAG AA for body text).
pub const MIN_TEXT_CONTRAST: f64 = 4.5;
/// The least contrast a graphic or a control's boundary needs against what it sits on (WCAG 1.4.11).
pub const MIN_BOUNDARY_CONTRAST: f64 = 3.0;
/// What the inks aim for: a little over the minimum, so that each colour, rounded to its 8-bit channels when it is
/// written into the page, still meets the minimum.
pub const INK_AIM: f64 = MIN_TEXT_CONTRAST + 0.1;
/// How far a colour moves per try: a fiftieth of the way.
const STEP: f64 = 0.02;
/// The tries along one way.
const STEPS: u8 = 50;
/// The soft fill of its own colour a coloured text sits on: a pill or a badge, 22 % of it over a card.
const TINTS: [f64; 1] = [0.22];

/// The colours of one palette that text is drawn in, made legible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inks {
    /// The main text on the raised containers (menus, lists, dialogs, notices), which are nearer to it than the page.
    pub fg_raised: String,
    /// Secondary text.
    pub fg_muted: String,
    /// The main accent.
    pub primary: String,
    /// The second accent.
    pub secondary: String,
    /// The third accent.
    pub tertiary: String,
    /// Losses and errors.
    pub error: String,
    /// Wins.
    pub success: String,
    /// Text and icons on an accent fill.
    pub on_accent: String,
}

impl Inks {
    /// The five accents, which double as fills under [`Inks::on_accent`].
    #[must_use]
    pub fn accents(&self) -> [&str; 5] {
        [
            &self.primary,
            &self.secondary,
            &self.tertiary,
            &self.error,
            &self.success,
        ]
    }
}

impl Scheme {
    /// This palette's text colours, legible on everything they sit on.
    #[must_use]
    pub fn inks(&self) -> Inks {
        let mut inks = Inks {
            fg_raised: self.toward_text(self.fg, |c| {
                [self.surface_high, self.surface_highest]
                    .iter()
                    .all(|raised| contrast(c, raised) >= INK_AIM)
            }),
            fg_muted: self.ink(self.fg_muted),
            primary: self.ink(self.primary),
            secondary: self.ink(self.secondary),
            tertiary: self.ink(self.tertiary),
            error: self.ink(self.error),
            success: self.ink(self.success),
            on_accent: String::new(),
        };
        inks.on_accent = self.ink_on(&inks.accents());
        inks
    }

    /// The surfaces any text sits on: the page, cards and the raised containers.
    #[must_use]
    pub fn surfaces(&self) -> [String; 5] {
        [
            self.bg.to_owned(),
            self.surface.to_owned(),
            mix(self.surface, self.bg, 0.5),
            self.surface_high.to_owned(),
            self.surface_highest.to_owned(),
        ]
    }

    /// What `color`, as text, is drawn on: the surfaces and its own soft fills.
    #[must_use]
    pub fn backs_of(&self, color: &str) -> Vec<String> {
        let mut backs = self.surfaces().to_vec();
        backs.extend(TINTS.iter().map(|amount| mix(color, self.surface, *amount)));
        backs
    }

    /// The switch's off boundary (its track's border and its knob): `outline` moved toward the text colour until it
    /// reaches [`MIN_BOUNDARY_CONTRAST`] on every surface, as far as the text colour and past it toward black or white.
    #[must_use]
    pub fn boundary(&self) -> String {
        let surfaces = self.surfaces();
        self.toward_text(self.outline, |c| {
            surfaces.iter().all(|s| contrast(c, s) >= MIN_BOUNDARY_CONTRAST)
        })
    }

    /// `color` moved toward the text colour until it reads on all its backs; past the text colour toward black (or
    /// white, in a dark palette) where even that doesn't.
    fn ink(&self, color: &str) -> String {
        self.toward_text(color, |c| self.backs_of(c).iter().all(|b| contrast(c, b) >= INK_AIM))
    }

    /// The first colour on the way from `color` to the text colour, then from the text colour to the far end, that
    /// `reads`; the far end when none does.
    fn toward_text(&self, color: &str, reads: impl Fn(&str) -> bool) -> String {
        let extreme = self.extreme();
        let path = (0..=STEPS).map(|i| mix(self.fg, color, f64::from(i) / f64::from(STEPS)));
        let beyond = (1..=STEPS).map(|i| mix(extreme, self.fg, f64::from(i) / f64::from(STEPS)));
        path.chain(beyond)
            .find(|candidate| reads(candidate))
            .unwrap_or_else(|| extreme.to_owned())
    }

    /// The far end of this palette's text: black on a light one, white on a dark one.
    fn extreme(&self) -> &'static str {
        if self.dark { "#ffffff" } else { "#000000" }
    }

    /// A soft fill of `color` over a card, at most `amount` of it, as strong as it can be while the main text (or,
    /// for a fill that only holds icons, `least` below 4.5:1) still reads on it.
    #[must_use]
    pub fn container(&self, color: &str, amount: f64, least: f64) -> String {
        let mut amount = amount;
        loop {
            let fill = mix(color, self.surface, amount);
            if contrast(self.fg, &fill) >= least || amount <= 0.0 {
                return fill;
            }
            amount = (amount - STEP).max(0.0);
        }
    }

    /// The page colour on accent fills, unless black or white reads better on the worst of them.
    fn ink_on(&self, fills: &[&str]) -> String {
        let worst = |ink: &str| fills.iter().map(|f| contrast(ink, f)).fold(f64::INFINITY, f64::min);
        // the far end from the text: what reads best on an accent fill when the page colour does not
        let extreme = if self.dark { "#000000" } else { "#ffffff" };
        if worst(self.bg) >= MIN_TEXT_CONTRAST || worst(self.bg) >= worst(extreme) {
            self.bg.to_owned()
        } else {
            extreme.to_owned()
        }
    }
}
