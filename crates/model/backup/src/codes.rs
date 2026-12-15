/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.077468
+ Revised: 	2026/12/15 12:49:58.370711
*/

//! The shapes of card and set codes, as `catalog/optcgapi.py` checks them, and their longest lengths: the widths of
//! the database's columns (`leader.code`, `card_set.code`), so a longer code is refused rather than cut short.

/// The longest card code the database keeps (`leader.code`, `VARCHAR(24)`).
pub const CARD_CODE_MAX: usize = 24;
/// The longest set code the database keeps (`card_set.code`, `VARCHAR(16)`).
pub const SET_CODE_MAX: usize = 16;

/// `value` is shaped like a set code: capital letters then digits, e.g. `"OP16"`, `"PRB01"`.
#[must_use]
pub fn is_set_code(value: &str) -> bool {
    let digits_from = value.find(|c: char| !c.is_ascii_uppercase()).unwrap_or(value.len());
    digits_from > 0 && value[digits_from..].bytes().all(|b| b.is_ascii_digit())
}

/// `value` is shaped like a card code: a set code, a dash, a number, e.g. `"OP01-001"`.
#[must_use]
pub fn is_card_code(value: &str) -> bool {
    value.split_once('-').is_some_and(|(set, number)| {
        is_set_code(set) && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
    })
}
