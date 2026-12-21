/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:00:00.000000
+ Revised: 	2026/12/21 14:20:54.227175
*/

//! The simulator's three optional numbers, as typed: the Swiss rounds, the top cut's size (`0` for no cut) and the
//! target rank. Blank means the table's value (the rules' row for the field size, or the cut for the target); a
//! value that can't be used is refused with a notice, and the field keeps what it had.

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

/// The top cut: `0` for no cut, or a power of two of at least 2.
#[must_use]
pub fn cut_typed(text: &str) -> Typed<Option<u32>> {
    match read_count(text) {
        CountText::Cleared => Typed::Unset,
        CountText::Number(0) => Typed::Set(None),
        CountText::Number(n) if n >= 2 && n.is_power_of_two() => Typed::Set(Some(n)),
        CountText::Number(_) | CountText::TooBig | CountText::NotWhole => Typed::Refused,
    }
}

/// The target rank: a whole number from 1 up.
#[must_use]
pub fn target_typed(text: &str) -> Typed<u32> {
    match read_count(text) {
        CountText::Cleared => Typed::Unset,
        CountText::Number(n) if n >= 1 => Typed::Set(n),
        CountText::Number(_) | CountText::TooBig | CountText::NotWhole => Typed::Refused,
    }
}

/// The text a value is kept and shown as: blank for the table's value, digits (`0` for no cut) otherwise.
#[must_use]
pub fn shown<T: ToString>(value: Option<T>) -> String {
    value.map(|v| v.to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{Typed, cut_typed, rounds_typed, shown, target_typed};

    #[test]
    fn rounds_are_a_count_up_to_the_most_swiss_rounds() {
        assert_eq!(rounds_typed("10"), Typed::Set(10));
        assert_eq!(rounds_typed(""), Typed::Unset);
        for text in ["0", "21", "x", "2.5", "99999999999"] {
            assert_eq!(rounds_typed(text), Typed::Refused, "{text}");
        }
    }

    #[test]
    fn a_cut_is_zero_for_none_or_a_power_of_two() {
        assert_eq!(cut_typed("0"), Typed::Set(None));
        assert_eq!(cut_typed("32"), Typed::Set(Some(32)));
        assert_eq!(cut_typed(""), Typed::Unset);
        for text in ["1", "6", "12", "-8"] {
            assert_eq!(cut_typed(text), Typed::Refused, "{text}");
        }
    }

    #[test]
    fn a_target_is_a_rank_from_one_up() {
        assert_eq!(target_typed("64"), Typed::Set(64));
        assert_eq!(target_typed("0"), Typed::Refused);
        assert_eq!(target_typed(""), Typed::Unset);
    }

    #[test]
    fn a_blank_value_is_kept_blank_and_no_cut_is_kept_as_zero() {
        assert_eq!(shown::<u32>(None), "");
        assert_eq!(shown(Some(8_u32)), "8");
    }
}
