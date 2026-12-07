/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:34.141567
+ Revised: 	2026/12/05 21:53:26.196107
*/

//! Every reason a backup is refused reads in every language: each template the parser can produce is in the
//! translation tables (`i18n/translations.py`'s `BackupError` texts), with every value filled in.

use timtapper_backup::parse_backup;
use timtapper_i18n::Lang;

/// One broken file per way a backup can be refused.
const BROKEN: &[&str] = &[
    "not json",
    "[1]",
    r#"{"format": "timtapper-backup", "version": 9, "events": []}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": {}}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [1]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "nope", "date": "2026-01-01"}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "soon"}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": 5, "event_type": "locals", "date": "2026-01-01"}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "placement": 0}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "placement": 9, "players": 8}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "dropped": "yes"}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": 1}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [1]}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [{"kind": "x"}]}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [{"kind": "swiss", "best_of": 2}]}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [{"kind": "bye", "opponent": "OP01-001"}]}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [{"kind": "swiss", "games": [{}, {}]}]}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [{"kind": "swiss", "games": [1]}]}]}"#,
    r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x", "event_type": "locals", "date": "2026-01-01", "rounds": [{"kind": "swiss", "games": [{"result": "X"}]}]}]}"#,
];

#[test]
fn every_refusal_is_translated_with_its_values() {
    for json in BROKEN {
        let error = parse_backup(json.as_bytes()).expect_err("refused");
        let english = error.to_string();
        assert!(!english.contains('{'), "{json}: {english}");
        for lang in [Lang::Es, Lang::Gl] {
            let text = error.translated(&|s: &str| lang.translate(s));
            assert_ne!(text, english, "{lang:?} has no text for {:?}", error.template);
            assert!(!text.contains('{'), "{text}");
        }
    }
}
