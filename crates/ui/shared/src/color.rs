/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.856135
+ Revised: 	2026/12/15 15:01:55.413259
*/

//! Colour arithmetic on `#rrggbb` strings: blending, as the Python app's (1.5.0) `ui/theme.py`'s `mix`, and WCAG
//! contrast.

/// `amount` of `color` blended over `base` (0 gives `base`, 1 gives `color`), as `#rrggbb`; channels round half to
/// even, as Python's `round`.
#[must_use]
pub fn mix(color: &str, base: &str, amount: f64) -> String {
    let (c, b) = (channels(color), channels(base));
    let blend = |i: usize| {
        let v = (f64::from(b[i]) + (f64::from(c[i]) - f64::from(b[i])) * amount).round_ties_even();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a blend of two bytes"
        )]
        let byte = v.clamp(0.0, 255.0) as u8;
        byte
    };
    format!("#{:02x}{:02x}{:02x}", blend(0), blend(1), blend(2))
}

/// A `#rrggbb` colour's bytes; black for anything else (the palettes are literal and tested).
fn channels(hex: &str) -> [u8; 3] {
    timtapper_catalog::rgb(hex).unwrap_or([0, 0, 0])
}

/// The WCAG contrast ratio of two `#rrggbb` colours, from 1 to 21.
#[must_use]
pub fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn luminance(hex: &str) -> f64 {
    let linear = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b] = channels(hex);
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}
