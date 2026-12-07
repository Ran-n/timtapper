/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.668988
+ Revised: 	2026/12/05 21:44:39.935297
*/

//! Numbers as the screens and cards show them.

/// A win rate as a whole percent, halves rounded up (5-3 is 63%, as people round), `"—"` for none.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a rate is 0 to 1, so the percent is 0 to 100"
)]
pub fn percent(rate: Option<f64>) -> String {
    // 1e-9: 0.285 * 100 lands just under 28.5
    rate.map_or_else(
        || "—".to_owned(),
        |r| format!("{}%", (r * 100.0 + 0.5 + 1e-9).floor() as u32),
    )
}
