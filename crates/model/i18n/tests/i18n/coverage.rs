/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 13:11:58.415352
+ Revised: 	2026/12/08 13:11:58.415352
*/

//! Every text the code looks up is in every table: the literals the sources pass to a lookup or mark with
//! `to_translate`, the event types and card colours, and no text reaches a lookup by a name the check can't see.

use std::collections::BTreeSet;

use timtapper_events::EventType;
use timtapper_i18n::{Lang, event_name_template, event_type_label};

use crate::scan;

/// The texts in `used` that no table has.
fn missing(used: &BTreeSet<String>) -> Vec<&String> {
    let known: BTreeSet<&str> = Lang::Es.table().into_iter().map(|(k, _)| k).collect();
    used.iter().filter(|k| !known.contains(k.as_str())).collect()
}

#[test]
fn every_text_the_code_looks_up_is_translated() {
    let (mut used, _) = scan::sources();
    for key in EventType::ALL {
        used.insert(event_type_label(&|s: &str| s.to_owned(), key));
        used.insert(event_name_template(&|s: &str| s.to_owned(), key));
    }
    used.extend(
        timtapper_catalog::CARD_COLORS
            .iter()
            .map(|(name, _)| (*name).to_owned()),
    );
    let missing = missing(&used);
    assert!(missing.is_empty(), "missing from every table: {missing:?}");
}

#[test]
fn every_text_passed_by_name_is_accounted_for() {
    let (_, by_name) = scan::sources();
    let unaccounted = scan::unaccounted(&by_name);
    assert!(
        unaccounted.is_empty(),
        "texts looked up by name, unseen by the check: {unaccounted:?}; write the value as `to_translate(\"…\")` and \
         add the name to scan::BY_NAME, or walk the values in a test"
    );
}

#[test]
fn a_missing_text_passed_through_a_variable_is_caught() {
    let source = "let label = to_translate(\"A text no table has\");\nappearance.tr(label);\nappearance.tr(\n    \"Events\",\n);";
    let (literals, by_name) = scan::calls(source);
    assert_eq!(
        literals,
        ["Events", "A text no table has"],
        "a literal on the next line is read too"
    );
    let used: BTreeSet<String> = literals.into_iter().collect();
    assert_eq!(missing(&used), [&"A text no table has".to_owned()]);
    assert!(
        scan::unaccounted(&by_name.into_iter().collect()).is_empty(),
        "`label` is accounted for"
    );
    let (_, by_name) = scan::calls("appearance.tr(title)");
    assert_eq!(scan::unaccounted(&by_name.into_iter().collect()), [&"title".to_owned()]);
}
