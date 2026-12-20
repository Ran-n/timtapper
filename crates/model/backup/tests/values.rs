/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 03:00:51.636021
+ Revised: 	2026/12/20 03:00:51.636021
*/

//! A value read from the file is shown as it is: a value that looks like a placeholder (`{event}`) is not replaced by
//! the place's numbers, on either the English text or a translated one.

use timtapper_backup::parse_backup;
use timtapper_i18n::Lang;

#[test]
fn a_value_from_the_file_that_looks_like_a_placeholder_is_shown_as_it_is() {
    let json = r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [{"kind": "swiss", "games": [{"result": "{event}"}]}]}]}"#;
    let error = parse_backup(json.as_bytes()).expect_err("refused");
    let english = error.to_string();
    assert!(english.contains("'{event}'"), "the value is kept: {english}");
    assert!(english.starts_with("event 1, round 1, game 1"), "{english}");
    let spanish = error.translated(&|s: &str| Lang::Es.translate(s));
    assert!(spanish.contains("'{event}'"), "the value is kept in Spanish: {spanish}");
}
