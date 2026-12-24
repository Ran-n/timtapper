/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:08:37.775260
+ Revised: 	2026/12/25 00:04:27.400620
*/

//! The checks a change passes before storage sees it, and the database's limits, at each edge and one past it.

use timtapper_events::{
    COUNT_MAX, EVENT_NAME_MAX, Game, Kind, LeaderRef, Refusal, Round, STORE_MAX, check_best_of, check_game,
    check_place_in_field, check_placement, check_players, checked_date, checked_name, checked_store, is_count,
    is_iso_date, numbered,
};

#[test]
fn a_count_runs_from_one_to_the_most_the_database_takes() {
    assert!(!is_count(0));
    assert!(is_count(1));
    assert!(is_count(COUNT_MAX));
    assert!(!is_count(COUNT_MAX + 1));
}

#[test]
fn an_iso_date_has_a_four_digit_year_and_a_month_and_day_that_exist() {
    for good in [
        "2024-01-31",
        "2024-04-30",
        "2024-12-31",
        "0001-01-01",
        "2024-02-29",
        "2000-02-29",
        "2023-02-28",
    ] {
        assert!(is_iso_date(good), "{good}");
    }
    for bad in [
        "2024-01-32", // 31-day month
        "2024-04-31", // 30-day month
        "2023-02-29", // not a leap year
        "1900-02-29", // a century that isn't one
        "2024-02-30",
        "2024-13-01",
        "2024-00-10",
        "2024-01-00",
        "0000-01-01",
        "24-01-01",
        "2024-1-01",
        "2024-01-1",
        "2024-0a-01",
        "+024-01-01",
        "2024-01",
        "2024-01-01-01",
        "",
    ] {
        assert!(!is_iso_date(bad), "{bad}");
    }
}

#[test]
fn a_name_is_trimmed_required_and_at_most_its_limit_in_characters() {
    assert_eq!(checked_name("  Regional  "), Ok("Regional".to_owned()));
    assert_eq!(checked_name("   "), Err(Refusal::NameRequired));
    let longest = "é".repeat(EVENT_NAME_MAX); // characters, not bytes
    assert_eq!(checked_name(&longest), Ok(longest.clone()));
    assert_eq!(checked_name(&format!("{longest}e")), Err(Refusal::NameTooLong));
}

#[test]
fn a_store_is_at_most_its_limit_in_characters_and_may_be_empty() {
    assert_eq!(checked_store(""), Ok(String::new()));
    let longest = "é".repeat(STORE_MAX);
    assert_eq!(checked_store(&longest), Ok(longest.clone()));
    assert_eq!(checked_store(&format!("{longest}e")), Err(Refusal::StoreTooLong));
}

#[test]
fn a_date_is_kept_as_given_when_it_is_one() {
    assert_eq!(checked_date("2024-02-29"), Ok("2024-02-29".to_owned()));
    assert_eq!(checked_date("2024-02-30"), Err(Refusal::InvalidDate));
}

#[test]
fn a_placement_and_a_player_count_are_counts_when_given() {
    assert_eq!(check_placement(None), Ok(()));
    assert_eq!(check_placement(Some(1)), Ok(()));
    assert_eq!(check_placement(Some(0)), Err(Refusal::InvalidPlacement));
    assert_eq!(check_players(None), Ok(()));
    assert_eq!(check_players(Some(1)), Ok(()));
    assert_eq!(check_players(Some(0)), Err(Refusal::InvalidPlayers));
}

#[test]
fn a_placement_is_never_past_the_field() {
    assert_eq!(check_place_in_field(Some(3), Some(4)), Ok(()));
    assert_eq!(check_place_in_field(Some(4), Some(4)), Ok(()));
    assert_eq!(
        check_place_in_field(Some(5), Some(4)),
        Err(Refusal::PlacementPastPlayers {
            placement: 5,
            players: 4
        })
    );
    assert_eq!(check_place_in_field(Some(5), None), Ok(()));
    assert_eq!(check_place_in_field(None, Some(4)), Ok(()));
}

#[test]
fn a_round_is_a_best_of_one_or_three() {
    assert_eq!(check_best_of(1), Ok(1));
    assert_eq!(check_best_of(3), Ok(3));
    for bad in [0, 2, 4] {
        assert_eq!(check_best_of(bad), Err(Refusal::InvalidBestOf));
    }
}

fn round(kind: Kind, best_of: u8) -> Round {
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 1,
        kind,
        opponent: (kind != Kind::Bye).then(|| LeaderRef {
            code: "OP01-060".into(),
            name: "Donquixote".into(),
        }),
        best_of,
        notes: String::new(),
        games: (1..=best_of)
            .map(|game_no| Game {
                game_no,
                ..Game::default()
            })
            .collect(),
    }
}

#[test]
fn only_a_played_rounds_own_games_can_change() {
    let three = round(Kind::TopCut, 3);
    assert_eq!(check_game(&three, 1), Ok(()));
    assert_eq!(check_game(&three, 3), Ok(()));
    assert_eq!(
        check_game(&three, 0),
        Err(Refusal::NoSuchGame { game_no: 0, best_of: 3 })
    );
    assert_eq!(
        check_game(&three, 4),
        Err(Refusal::NoSuchGame { game_no: 4, best_of: 3 })
    );
    assert_eq!(check_game(&round(Kind::Swiss, 1), 1), Ok(()));
    assert_eq!(check_game(&round(Kind::Bye, 1), 1), Err(Refusal::ByeHasNoGames));
}

#[test]
fn a_numbered_name_carries_digits_only() {
    assert_eq!(numbered("Local #{n}", "Local #12"), Some(12));
    assert_eq!(
        numbered("Local #{n}", "Local #+3"),
        None,
        "a sign isn't a digit, though u64's parser takes it"
    );
    assert_eq!(numbered("Local #{n}", "Local #"), None);
}
