/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:19.336992
+ Revised: 	2026/12/20 17:15:16.700317
*/

//! Reading optcgapi.com's card and set lists.

use proptest::prelude::*;
use serde_json::{Value, json};
use timtapper_catalog::LeaderRecord;
use timtapper_catalog::optcgapi::{
    CODE_MAX, NAME_MAX, SET_CODE_MAX, image_url, list_url, parse_leaders, parse_sources,
};

fn card(code: &str, name: &str, color: &str, image_id: Option<&str>) -> Value {
    json!({
        "card_set_id": code,
        "card_name": name,
        "card_color": color,
        "card_type": "Leader",
        "card_image_id": image_id.unwrap_or(code),
        "set_name": "Romance Dawn",
    })
}

fn codes(records: &[LeaderRecord]) -> Vec<&str> {
    records.iter().map(|r| r.code.as_str()).collect()
}

#[test]
fn alternate_arts_collapse_and_other_cards_are_skipped() {
    let mut character = card("OP01-016", "Nami", "Red", None);
    character["card_type"] = json!("Character");
    let cards = [
        card("OP01-001", "Roronoa Zoro", "Red", None),
        card("OP01-001", "Roronoa Zoro (Parallel)", "Red", Some("OP01-001_p1")),
        card("OP01-002", "Trafalgar Law", "Red Green", None),
        character,
    ];
    let leaders = parse_leaders(&cards);
    assert_eq!(codes(&leaders), ["OP01-001", "OP01-002"]);
    assert_eq!(leaders[0].name, "Roronoa Zoro");
    assert_eq!(leaders[1].colors, ["Red", "Green"]);
    assert_eq!(leaders[0].set_name.as_deref(), Some("Romance Dawn"));
}

#[test]
fn the_base_print_wins_over_an_earlier_alternate_art() {
    let cards = [
        card("OP01-001", "Zoro (Alt)", "Red", Some("OP01-001_p1")),
        card("OP01-001", "Roronoa Zoro", "Green", None),
    ];
    let leaders = parse_leaders(&cards);
    assert_eq!(
        (leaders[0].name.as_str(), leaders[0].colors.as_slice()),
        ("Roronoa Zoro", &["Green".to_owned()][..])
    );
}

/// EB05's reprint of OP13-100 has the base picture's id and its own set's name.
#[test]
fn a_later_sets_reprint_doesnt_replace_the_first_base_print() {
    let cards = [
        card_with(
            "OP13-100",
            "Jewelry Bonney (100) (Alternate Art)",
            "Carrying On His Will",
        ),
        card_with("OP13-100", "Jewelry Bonney (100) (Heroine Leader)", "Extra Booster"),
    ];
    let leaders = parse_leaders(&cards);
    assert_eq!(leaders[0].set_name.as_deref(), Some("Carrying On His Will"));
}

#[test]
fn malformed_colourless_and_non_object_entries_are_skipped() {
    let cards = [
        card("bad", "X", "Red", None),
        card("OP01-003", "Y", "Grey", None),
        json!("not a card"),
        json!(7),
        card("OP01-004", "Z", "Blue", None),
    ];
    assert_eq!(codes(&parse_leaders(&cards)), ["OP01-004"]);
}

#[test]
fn non_text_fields_read_as_missing() {
    let mut odd = card("OP01-005", "Kid", "Red", None);
    odd["card_name"] = json!(null);
    odd["set_name"] = json!(12);
    let mut no_code = card("OP01-006", "A", "Red", None);
    no_code["card_set_id"] = json!(6);
    let leaders = parse_leaders(&[odd, no_code]);
    assert_eq!(codes(&leaders), ["OP01-005"]);
    assert_eq!(
        (leaders[0].name.as_str(), leaders[0].set_name.clone()),
        ("OP01-005", None)
    );
}

#[test]
fn source_ids_are_read_as_text_or_numbers() {
    let sets = [
        json!({"set_id": "OP-01"}),
        json!({"set_id": 2}),
        json!({"set_id": ""}),
        json!({"other": 1}),
        json!(3),
    ];
    let ids: Vec<String> = parse_sources(&sets, "set_id").into_iter().collect();
    assert_eq!(ids, ["2", "OP-01"]);
}

#[test]
fn urls_are_the_python_apps() {
    assert_eq!(list_url("allSets"), "https://optcgapi.com/api/allSets/");
    assert_eq!(
        image_url("OP01-001"),
        "https://optcgapi.com/media/static/Card_Images/OP01-001.jpg"
    );
}

fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i32>().prop_map(|n| json!(n)),
        "[A-Za-z0-9 ()-]{0,12}".prop_map(Value::String),
    ];
    leaf.prop_recursive(2, 16, 4, |inner| {
        prop::collection::btree_map(
            prop_oneof![
                Just("card_type".to_owned()),
                Just("card_set_id".to_owned()),
                Just("card_color".to_owned()),
                "[a-z_]{1,8}"
            ],
            inner,
            0..5,
        )
        .prop_map(|m| Value::Object(m.into_iter().collect()))
    })
}

proptest! {
    #[test]
    fn parse_leaders_never_panics_and_gives_sorted_unique_well_formed_codes(cards in prop::collection::vec(any_json(), 0..8)) {
        let leaders = parse_leaders(&cards);
        let list = codes(&leaders);
        let mut sorted = list.clone();
        sorted.sort_unstable();
        sorted.dedup();
        prop_assert_eq!(&list, &sorted);
        prop_assert!(leaders.iter().all(|l| timtapper_catalog::is_card_code(&l.code) && !l.colors.is_empty()));
    }
}

#[test]
fn without_a_base_print_the_first_alternate_art_is_kept() {
    let cards = [
        card("OP01-001", "Zoro (Alt 1)", "Red", Some("OP01-001_p1")),
        card("OP01-001", "Zoro (Alt 2)", "Green", Some("OP01-001_p2")),
    ];
    let leaders = parse_leaders(&cards);
    assert_eq!(codes(&leaders), ["OP01-001"]);
    assert_eq!(leaders[0].colors, ["Red"]);
}

/// A leader card with its code, name and set name as given.
fn card_with(code: &str, name: &str, set_name: &str) -> Value {
    json!({
        "card_set_id": code,
        "card_name": name,
        "card_color": "Red",
        "card_type": "Leader",
        "card_image_id": code,
        "set_name": set_name,
    })
}

#[test]
fn a_text_over_its_column_skips_the_leader_and_one_at_the_column_size_is_kept() {
    let fitting_code = format!("OP01-{}", "1".repeat(CODE_MAX - "OP01-".len()));
    let long_code = format!("OP01-{}", "1".repeat(CODE_MAX - "OP01-".len() + 1));
    let fitting_name = "N".repeat(NAME_MAX);
    let long_name = "N".repeat(NAME_MAX + 1);
    let long_set = "S".repeat(NAME_MAX + 1);
    let fitting_set = format!("{}-001", "A".repeat(SET_CODE_MAX));
    let long_set_code = format!("{}-001", "A".repeat(SET_CODE_MAX + 1));
    let cards = [
        card_with(&fitting_code, "Fits", "Romance Dawn"),
        card_with(&long_code, "Too long code", "Romance Dawn"),
        card_with("OP02-001", &long_name, "Romance Dawn"),
        card_with("OP03-001", &fitting_name, &long_set),
        card_with(&long_set_code, "Too long set code", "Romance Dawn"),
        card_with(&fitting_set, "Set code at the size", "Romance Dawn"),
        card_with("OP04-001", &fitting_name, "Romance Dawn"),
    ];
    assert_eq!(
        codes(&parse_leaders(&cards)),
        [fitting_set.as_str(), fitting_code.as_str(), "OP04-001"]
    );
}
