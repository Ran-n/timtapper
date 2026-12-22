/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 12:00:00.000000
+ Revised: 	2026/12/22 17:46:56.479263
*/

//! The short name of an imported event: the game, the type, the date, the set, the region and the filler taken out;
//! what is left, else the store, else the type's own words. The titles are anonymised: the patterns of TCG+'s series
//! titles, with fake places and stores.

use timtapper_tcg_import::short_name;

#[test]
fn the_game_the_type_the_date_the_set_and_the_region_go() {
    assert_eq!(
        short_name(Some("[Europe] ONE PIECE CARD GAME OP-18 Release Event"), Some("Shop A")).as_deref(),
        Some("Shop A"),
        "nothing left: the store's name"
    );
    assert_eq!(
        short_name(Some("[NOVEMBER]ONE PIECE Store Tournament Event[ENG]"), Some("Shop A")).as_deref(),
        Some("Shop A")
    );
    assert_eq!(
        short_name(Some("[July 2026] OP Store Tournament Event"), Some("Shop A")).as_deref(),
        Some("Shop A")
    );
}

#[test]
fn a_city_is_what_is_left() {
    assert_eq!(
        short_name(Some("Regional Madrid December 2026"), Some("Shop A")).as_deref(),
        Some("Madrid")
    );
    assert_eq!(
        short_name(Some("【December】Madrid Store Championship 2026"), None).as_deref(),
        Some("Madrid")
    );
}

#[test]
fn seasons_ranges_and_set_codes_go() {
    assert_eq!(
        short_name(Some("【December】Championship 26-27 Regionals Season 2 [EU]"), None).as_deref(),
        Some("Championship")
    );
    assert_eq!(
        short_name(Some("Set Sail Event [LD-01]"), Some("Shop A")).as_deref(),
        Some("Shop A")
    );
    assert_eq!(
        short_name(
            Some("[Europe] Beginners Deck Party 2026 [ST-31]~[ST-36]"),
            Some("Shop A")
        )
        .as_deref(),
        Some("Shop A")
    );
}

#[test]
fn a_date_range_and_the_filler_go() {
    assert_eq!(
        short_name(
            Some("ONE PIECE CARD GAME Extra Grand Battle for Stores 2026 September-October"),
            Some("Shop A")
        )
        .as_deref(),
        Some("Shop A")
    );
    assert_eq!(
        short_name(
            Some("ONE PIECE CARD GAME 4th Anniversary Event (OP-17 Release Event)"),
            None
        )
        .as_deref(),
        Some("4th Anniversary")
    );
}

#[test]
fn ordinal_noise_goes_and_a_type_alone_gives_its_own_words() {
    assert_eq!(
        short_name(Some("ONE PIECE CARD GAME Pirates Party 2026 Vol.1"), None).as_deref(),
        Some("Pirates Party")
    );
    assert_eq!(
        short_name(Some("[Europe] Heroines Battle Vol.2 [EB-05]"), None).as_deref(),
        Some("Heroines")
    );
    assert_eq!(
        short_name(Some("Local #3 Madrid"), None).as_deref(),
        Some("Local Madrid"),
        "a number that is not the only thing left goes; the city stays"
    );
}

#[test]
fn a_word_that_only_starts_like_a_type_stays() {
    assert_eq!(
        short_name(Some("International Madrid Regional"), None).as_deref(),
        Some("International Madrid")
    );
}

#[test]
fn a_plural_of_the_type_goes_too() {
    assert_eq!(short_name(Some("Regionals Madrid"), None).as_deref(), Some("Madrid"));
}

#[test]
fn a_blank_or_bare_title_still_gives_a_name_or_none() {
    assert_eq!(short_name(None, None), None);
    assert_eq!(short_name(Some("   "), None), None);
    assert_eq!(
        short_name(Some("2026"), None).as_deref(),
        Some("2026"),
        "the title as it is when nothing else says more"
    );
}
