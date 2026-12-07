/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:18.336636
+ Revised: 	2026/12/05 21:44:35.519463
*/

//! The bundled `leaders.json`: sane, in the Python format, and written back byte for byte.

use timtapper_catalog::{Bundled, CatalogError, is_card_code, is_main_set, set_code_of};

use crate::BUNDLED;

#[test]
fn the_bundled_catalogue_is_sane() {
    let bundled = Bundled::parse(BUNDLED).expect("parses");
    assert!(bundled.leaders.len() >= 130, "{} leaders", bundled.leaders.len());
    let mut codes: Vec<&str> = bundled.leaders.iter().map(|l| l.code.as_str()).collect();
    let listed = codes.clone();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(listed, codes, "sorted by code, each once");
    for leader in &bundled.leaders {
        assert!(
            is_card_code(&leader.code) && !leader.name.is_empty() && !leader.colors.is_empty(),
            "{leader:?}"
        );
        assert_eq!(set_code_of(&leader.code), Some(leader.set_code.as_str()));
    }
}

#[test]
fn the_bundled_sources_list_every_set_once_and_every_main_set_has_a_date() {
    let bundled = Bundled::parse(BUNDLED).expect("parses");
    let mut sources = bundled.sources.clone();
    sources.sort_unstable();
    sources.dedup();
    assert_eq!(sources.len(), bundled.sources.len());
    for leader in bundled.leaders.iter().filter(|l| is_main_set(&l.set_code)) {
        assert!(
            bundled.releases.contains_key(&leader.set_code),
            "{} has no release date",
            leader.set_code
        );
    }
}

#[test]
fn writing_the_bundled_file_gives_back_its_bytes() {
    let bundled = Bundled::parse(BUNDLED).expect("parses");
    assert_eq!(bundled.to_json().expect("writes"), BUNDLED.replace("\r\n", "\n"));
}

#[test]
fn a_file_built_before_sources_and_dates_were_recorded_still_reads() {
    let old = r#"{"leaders": [{"code": "OP01-001", "name": "Zoro", "set_code": "OP01", "colors": ["Red"]}]}"#;
    let bundled = Bundled::parse(old).expect("parses");
    assert!(bundled.sources.is_empty() && bundled.releases.is_empty());
    assert_eq!(bundled.leaders[0].set_name, None);
}

#[test]
fn a_broken_file_or_a_date_that_is_no_day_is_refused() {
    for bad in ["", "{}", "[]", r#"{"leaders": [], "releases": {"OP01": "2026-02-30"}}"#] {
        assert!(matches!(Bundled::parse(bad), Err(CatalogError::Invalid(_))), "{bad:?}");
    }
}
