/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:00:00.000000
+ Revised: 	2026/12/25 18:00:01.909996
*/

//! The rounds as typed. Blank means the rules' number for the field size; a value that can't be used is refused with a
//! notice, and the field keeps what it had.

use timtapper_standings::MAX_ROUNDS;
use timtapper_ui_shared::{CountText, read_count};

/// What a field holds as typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typed<T> {
    /// Blank: the table's value.
    Unset,
    /// A value the simulator can use.
    Set(T),
    /// Typed, but not usable.
    Refused,
}

/// The Swiss rounds: a whole number from 1 up to [`MAX_ROUNDS`].
#[must_use]
pub fn rounds_typed(text: &str) -> Typed<usize> {
    match read_count(text) {
        CountText::Cleared => Typed::Unset,
        CountText::Number(n) => match usize::try_from(n) {
            Ok(rounds) if (1..=MAX_ROUNDS).contains(&rounds) => Typed::Set(rounds),
            _ => Typed::Refused,
        },
        CountText::TooBig | CountText::NotWhole => Typed::Refused,
    }
}

#[cfg(test)]
mod tests {
    use super::{Typed, rounds_typed};

    #[test]
    fn rounds_are_a_count_up_to_the_most_swiss_rounds() {
        assert_eq!(rounds_typed("10"), Typed::Set(10));
        assert_eq!(rounds_typed(""), Typed::Unset);
        for text in ["0", "21", "x", "2.5", "99999999999"] {
            assert_eq!(rounds_typed(text), Typed::Refused, "{text}");
        }
    }
}
