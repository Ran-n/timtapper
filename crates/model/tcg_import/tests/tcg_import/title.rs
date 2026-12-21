/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:16.780540
+ Revised: 	2026/12/21 15:24:54.228098
*/

//! The series title → event type rules (TODO 46, step 5): every shape the real titles had, in the order of the rules.

use timtapper_tcg_import::event_type_of;

fn key(title: &str) -> &'static str {
    event_type_of(Some(title)).key()
}

#[test]
fn the_store_tournament_and_its_kin_are_locals() {
    assert_eq!(key("[December 2026] OP Store Tournament Event"), "locals");
    assert_eq!(key("Instant Event"), "locals");
    assert_eq!(key("[Europe] Beginners Deck Party Kit 2026"), "locals");
    assert_eq!(key("[Europe] Set Sail Event [LD-01]"), "locals");
    assert_eq!(key("Store Anniversary Tournament"), "locals");
}

#[test]
fn a_release_event_is_release_also_inside_an_anniversary_event() {
    assert_eq!(
        key("[Europe] ONE PIECE CARD GAME ST-37 & ST-38 Release Event"),
        "release"
    );
    assert_eq!(key("Anniversary Event (ST-30 Release Event)"), "release");
}

#[test]
fn the_store_treasure_cup_is_not_the_treasure_cup() {
    assert_eq!(
        key("ONE PIECE CARD GAME Store Treasure Cup 2026 December"),
        "store_treasure_cup"
    );
    assert_eq!(key("Treasure Cup 2026"), "treasure_cup");
}

#[test]
fn heroines_extra_battle_flagship_and_sealed_have_their_own_types() {
    assert_eq!(key("[Europe] Heroines Battle Vol.2 [OP-14]"), "heroines_battle");
    assert_eq!(
        key("ONE PIECE CARD GAME Extra Grand Battle for Stores 2026 June"),
        "extra_battle"
    );
    assert_eq!(key("Flagship Battle 2026"), "flagship");
    assert_eq!(key("Sealed Battle Vol.1"), "sealed");
}

#[test]
fn the_team_formats_are_team() {
    assert_eq!(key("[EN] ONE PIECE CARD GAME Store 2on2 Battle"), "team");
    assert_eq!(key("ONE PIECE CARD GAME 3on3 Cup"), "team");
    assert_eq!(key("Team Battle Night"), "team");
}

#[test]
fn a_store_championship_is_store_championship() {
    assert_eq!(
        key("CS26-27 Store Championship October (Season 2) [EU]"),
        "store_championship"
    );
}

#[test]
fn pirates_party_is_pirates_party() {
    assert_eq!(key("ONE PIECE CARD GAME Pirates Party 2026 Vol.1"), "pirates_party");
}

#[test]
fn a_regional_is_regional_even_inside_a_championship_title() {
    assert_eq!(
        key("【December】Championship 26-27 Regionals Season 2 [EU]"),
        "regional"
    );
    assert_eq!(key("Regional Qualifier"), "regional");
}

#[test]
fn national_and_world_are_their_own_tiers_but_not_inside_other_words() {
    assert_eq!(key("National Championship 2026"), "national");
    assert_eq!(key("World Championship 2026"), "worlds");
    assert_eq!(key("[Europe] International Store Event"), "other");
}

#[test]
fn a_blank_or_unknown_title_is_other() {
    assert_eq!(event_type_of(None).key(), "other");
    assert_eq!(event_type_of(Some("   ")).key(), "other");
    assert_eq!(key("Something new 2027"), "other");
}
