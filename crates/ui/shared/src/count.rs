/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:51:27.422860
+ Revised: 	2026/12/15 21:09:46.607195
*/

//! The text of a count field (a placement, a player count), read the same way wherever a count is typed. The field is
//! text, not a number input: a number input reads "3e" or "-" as no value at all, which could not be told from a cleared
//! field, so the digits are read here.

use timtapper_i18n::Translate;

/// What a count field's typed text says.
#[derive(Debug, PartialEq, Eq)]
pub enum CountText {
    /// Blank: no count.
    Cleared,
    /// A whole number, as typed (the store decides whether it is allowed).
    Number(u32),
    /// Digits that make a number too big for any count.
    TooBig,
    /// Anything that is not a whole number (a half-typed "3e", a lone "-", a fraction, a sign).
    NotWhole,
}

/// Reads a count field's typed text. Only ASCII digits make a number, so an invalid entry can't be taken for a cleared
/// field.
#[must_use]
pub fn read_count(text: &str) -> CountText {
    let text = text.trim();
    if text.is_empty() {
        return CountText::Cleared;
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return CountText::NotWhole;
    }
    text.parse::<u32>().map_or(CountText::TooBig, CountText::Number)
}

/// The sentence that tells a typed count was not saved because it is not a whole number.
#[must_use]
pub fn not_whole_count(tr: Translate<'_>) -> String {
    tr("Not saved: type a whole number from 1 up, or leave the field empty")
}

#[cfg(test)]
mod tests {
    use super::{CountText, read_count};

    #[test]
    fn an_empty_field_is_a_cleared_count() {
        assert_eq!(read_count(""), CountText::Cleared);
        assert_eq!(read_count("   "), CountText::Cleared);
    }

    #[test]
    fn digits_are_a_number_and_surrounding_spaces_are_ignored() {
        assert_eq!(read_count("3"), CountText::Number(3));
        assert_eq!(read_count(" 32 "), CountText::Number(32));
        assert_eq!(read_count("0"), CountText::Number(0));
    }

    #[test]
    fn an_entry_that_is_not_a_whole_number_is_not_read_as_cleared() {
        for text in ["3e", "-", "-3", "1.5", "+4", "x", "١"] {
            assert_eq!(read_count(text), CountText::NotWhole, "{text}");
        }
    }

    #[test]
    fn a_number_too_big_for_a_count_is_told_apart_from_one_not_typed() {
        assert_eq!(read_count("99999999999999"), CountText::TooBig);
    }

    #[test]
    fn the_sentence_for_a_text_that_is_not_a_whole_number_is_one_sentence() {
        let sentence = super::not_whole_count(&|s: &str| s.to_owned());
        assert_eq!(
            sentence,
            "Not saved: type a whole number from 1 up, or leave the field empty"
        );
    }
}
