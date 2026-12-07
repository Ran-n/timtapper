/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:26:21.273573
+ Revised: 	2026/12/07 00:27:45.188025
*/

//! Die faces: where the pips sit (`core/die.py`), shared by the app's die badges and the share cards, so a die
//! looks the same on screen and in a shared image.

/// What a die badge shows when you won the roll: six pips.
pub const WON_PIPS: u8 = 6;
/// What it shows when you lost it: one pip.
pub const LOST_PIPS: u8 = 1;
/// A pip's diameter, as a fraction of the face's side.
pub const PIP_DIAMETER: f32 = 0.2;
/// The face's corner radius, as a fraction of its side.
pub const CORNER_RADIUS: f32 = 0.22;

/// The pip centres of face `n` (1 to 6), as fractions of the face's side, in the standard layouts; none for any
/// other number.
#[must_use]
pub fn pips(n: u8) -> &'static [(f32, f32)] {
    match n {
        1 => &[(0.5, 0.5)],
        2 => &[(0.28, 0.28), (0.72, 0.72)],
        3 => &[(0.28, 0.28), (0.5, 0.5), (0.72, 0.72)],
        4 => &[(0.28, 0.28), (0.72, 0.28), (0.28, 0.72), (0.72, 0.72)],
        5 => &[(0.28, 0.28), (0.72, 0.28), (0.5, 0.5), (0.28, 0.72), (0.72, 0.72)],
        6 => &[
            (0.28, 0.25),
            (0.28, 0.5),
            (0.28, 0.75),
            (0.72, 0.25),
            (0.72, 0.5),
            (0.72, 0.75),
        ],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_face_has_its_number_of_pips_inside_the_face_and_no_other_number_has_any() {
        for n in 1..=6 {
            let face = pips(n);
            assert_eq!(face.len(), usize::from(n));
            assert!(
                face.iter()
                    .all(|&(x, y)| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y))
            );
        }
        assert!(pips(0).is_empty() && pips(7).is_empty());
    }
}
