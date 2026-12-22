/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:00:22.848496
+ Revised: 	2026/12/22 20:00:22.848496
*/

//! The Bandai card list reader against saved copies of its pages (`tests/golden/bandai`): the set menu, a booster,
//! a starter deck, a page with no leader, and a page cut off in the middle of a card.

use timtapper_leaders::bandai::{self, SetOption};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/golden/bandai/{name}", env!("CARGO_MANIFEST_DIR")))
        .expect("the fixture is in the repository")
}

fn menu() -> Vec<SetOption> {
    bandai::set_options(&fixture("op18_leaders.html")).expect("the menu reads")
}

fn set(menu: &[SetOption], code: &str) -> SetOption {
    menu.iter()
        .find(|option| option.code == code)
        .expect("in the menu")
        .clone()
}

#[test]
fn the_menu_gives_each_sets_id_kind_code_and_title_with_the_markup_removed() {
    let menu = menu();
    assert_eq!(
        menu.len(),
        62,
        "every set in the menu: 'No filter', 'Promotion card' and 'Other Product Card' are no sets"
    );
    assert_eq!(
        set(&menu, "OP-18"),
        SetOption {
            id: "569118".into(),
            kind: "BOOSTER PACK".into(),
            code: "OP-18".into(),
            title: "THE DOMINANCE OF GOD".into(),
        }
    );
    let premium = set(&menu, "PRB-02");
    assert_eq!(premium.kind, "PREMIUM BOOSTER");
    assert_eq!(premium.title, "ONE PIECE CARD THE BEST vol.2");
    assert_eq!(set(&menu, "ST-38").title, "Baroque Works");
}

#[test]
fn the_newest_two_of_each_main_kind_are_read_and_the_extras_are_not() {
    let menu = menu();
    let codes: Vec<&str> = bandai::newest(&menu, 2)
        .into_iter()
        .map(|option| option.code.as_str())
        .collect();
    assert_eq!(codes, ["OP-18", "OP-17", "ST-38", "ST-37"]);
}

#[test]
fn the_set_name_and_url_are_the_official_lists_and_the_sites() {
    let op18 = set(&menu(), "OP-18");
    assert_eq!(op18.set_name(), "Booster Pack OP-18: The Dominance Of God");
    assert_eq!(op18.url(), "https://en.onepiece-cardgame.com/cardlist/?series=569118");
    assert_eq!(set(&menu(), "ST-38").set_name(), "Starter Deck ST-38: Baroque Works");
}

#[test]
fn a_booster_page_gives_its_leaders_with_names_colours_and_sets() {
    let menu = menu();
    let leaders = bandai::leaders(&fixture("op18_leaders.html"), &set(&menu, "OP-18")).expect("reads");
    let codes: Vec<&str> = leaders.iter().map(|leader| leader.code.as_str()).collect();
    assert_eq!(
        codes,
        ["OP18-001", "OP18-021", "OP18-022", "OP18-041", "OP18-060", "OP18-079"]
    );
    let karoo = &leaders[0];
    assert_eq!(karoo.name, "Karoo");
    assert_eq!(karoo.colors, ["Red", "Blue"]);
    assert_eq!(karoo.set_code, "OP18");
    assert_eq!(
        karoo.set_name.as_deref(),
        Some("Booster Pack OP-18: The Dominance Of God")
    );
    assert_eq!(
        leaders[4].colors,
        ["Purple", "Black"],
        "a two-colour leader keeps the card's order"
    );
}

#[test]
fn a_starter_deck_page_gives_its_leader_as_the_official_list_has_it() {
    let menu = menu();
    let leaders = bandai::leaders(&fixture("st38_leaders.html"), &set(&menu, "ST-38")).expect("reads");
    assert_eq!(leaders.len(), 1);
    assert_eq!(leaders[0].code, "ST38-001");
    assert_eq!(leaders[0].name, "Mr.0(Crocodile)");
    assert_eq!(leaders[0].colors, ["Blue", "Black"]);
}

#[test]
fn a_parallel_picture_of_a_leader_is_not_a_second_leader() {
    let menu = menu();
    let page = fixture("op18_leaders.html");
    let first = page
        .find("<dl class=\"modalCol\" id=\"OP18-001\">")
        .expect("the leader is there");
    let block_end = first + page[first..].find("</dl>").expect("closed") + "</dl>".len();
    let block = &page[first..block_end];
    let parallel = block.replacen("id=\"OP18-001\"", "id=\"OP18-001_p1\"", 1);
    let with_parallel = format!("{page}{parallel}");
    let leaders = bandai::leaders(&with_parallel, &set(&menu, "OP-18")).expect("reads");
    assert_eq!(leaders.iter().filter(|leader| leader.code == "OP18-001").count(), 1);
}

#[test]
fn a_page_with_cards_and_no_leader_gives_no_leader() {
    let menu = menu();
    let leaders = bandai::leaders(&fixture("op18_no_leaders.html"), &set(&menu, "OP-18")).expect("reads");
    assert!(leaders.is_empty());
}

#[test]
fn a_page_cut_off_in_a_card_is_an_error_not_an_empty_list() {
    let menu = menu();
    let outcome = bandai::leaders(&fixture("op18_cut_off.html"), &set(&menu, "OP-18"));
    assert!(outcome.is_err(), "{outcome:?}");
}

#[test]
fn a_page_that_is_not_a_card_list_is_an_error() {
    let menu = menu();
    let outcome = bandai::leaders("<html><body>Maintenance</body></html>", &set(&menu, "OP-18"));
    assert!(outcome.is_err(), "{outcome:?}");
}

#[test]
fn a_page_without_a_menu_is_an_error() {
    assert!(bandai::set_options("<html><body>Maintenance</body></html>").is_err());
}
