/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:18.681012
+ Revised: 	2026/12/20 17:15:16.278522
*/

//! Card codes, set codes and clean names.

use proptest::prelude::*;
use timtapper_catalog::{clean_name, is_card_code, is_set_code, set_code_of};

#[test]
fn clean_name_drops_every_print_suffix() {
    let cases = [
        ("Monkey.D.Luffy (003)", "Monkey.D.Luffy"),
        ("Sanji (PRB01-001)", "Sanji"),
        ("Sanji (PRB01-001) (Alternate Art)", "Sanji"),
        ("Trafalgar Law - OP14-001", "Trafalgar Law"),
        ("Trafalgar Law - OP14-001 (Alternate Art)", "Trafalgar Law"),
        ("Roronoa Zoro (001) (Parallel)", "Roronoa Zoro"),
        ("Ace & Newgate", "Ace & Newgate"),
        ("Mr.0(Crocodile)", "Mr.0(Crocodile)"),
        ("Mr.3(Galdino) (056) (Alternate Art)", "Mr.3(Galdino)"),
        ("Mr.3(Galdino) - OP09-056 (Reprint)", "Mr.3(Galdino)"),
    ];
    for (raw, clean) in cases {
        assert_eq!(clean_name(raw), clean, "{raw:?}");
    }
}

/// Regressions of the Python app: a trailing space stopped the strip, and promo codes (`P-001`) have no set digits.
#[test]
fn clean_name_handles_the_python_regressions() {
    for (raw, clean) in [
        ("Sanji (Parallel) ", "Sanji"),
        ("  Trafalgar Law - OP14-001\t", "Trafalgar Law"),
        ("Monkey.D.Luffy - P-001", "Monkey.D.Luffy"),
    ] {
        assert_eq!(clean_name(raw), clean, "{raw:?}");
    }
}

#[test]
fn set_code_of_reads_the_prefix_and_refuses_malformed_codes() {
    for (code, set) in [("OP01-001", "OP01"), ("ST10-002", "ST10"), ("PRB01-001", "PRB01")] {
        assert_eq!(set_code_of(code), Some(set));
    }
    for bad in ["", "OP01", "op01-001", "OP01_001", "OP01-001\n"] {
        assert_eq!(set_code_of(bad), None, "{bad:?}");
    }
}

#[test]
fn only_card_codes_are_card_codes() {
    for code in ["OP01-001", "ST10-002", "PRB01-001", "P-001"] {
        assert!(is_card_code(code), "{code}");
    }
    for bad in [
        "",
        "OP01",
        "op01-001",
        "../OP01-001",
        "OP01-001\n",
        "OP01-001.webp",
        "..\\OP01-001",
        "OP01-001/x",
    ] {
        assert!(!is_card_code(bad), "{bad:?}");
    }
}

#[test]
fn only_set_codes_are_set_codes() {
    for (value, ok) in [
        ("OP16", true),
        ("PRB01", true),
        ("P", true),
        ("op16", false),
        ("OP-16", false),
        ("../OP16", false),
        ("", false),
        ("16", false),
    ] {
        assert_eq!(is_set_code(value), ok, "{value:?}");
    }
}

fn suffix() -> impl Strategy<Value = String> {
    prop_oneof![
        "\\([a-zA-Z0-9 ]{0,8}\\)".prop_map(|s| format!(" {s}")),
        "[A-Z]{1,3}[0-9]{0,2}-[0-9]{1,3}".prop_map(|c| format!(" - {c}")),
    ]
}

proptest! {
    #[test]
    fn clean_name_strips_any_suffix_chain(name in "[A-Za-z][A-Za-z.&' ]{0,15}[A-Za-z]", tails in prop::collection::vec(suffix(), 0..4)) {
        let raw = format!("{name}{}", tails.concat());
        prop_assert_eq!(clean_name(&raw), name.trim());
    }

    #[test]
    fn clean_name_is_idempotent(raw in ".{0,30}") {
        let once = clean_name(&raw);
        prop_assert_eq!(clean_name(&once), once.clone());
    }

    #[test]
    fn a_card_code_is_its_set_code_a_dash_and_digits(set in "[A-Z]{1,3}[0-9]{0,2}", number in "[0-9]{1,3}") {
        let code = format!("{set}-{number}");
        prop_assert!(is_card_code(&code));
        prop_assert_eq!(set_code_of(&code), Some(set.as_str()));
    }

    #[test]
    fn text_without_a_dash_is_no_card_code(text in "[^-]{0,20}") {
        prop_assert!(!is_card_code(&text));
    }
}

#[test]
fn only_a_last_bracket_with_no_bracket_inside_or_a_spaced_dash_code_is_a_suffix() {
    assert_eq!(clean_name("Nami (a)(b)"), "Nami", "both brackets, the last first");
    assert_eq!(
        clean_name("Luffy- OP01-001"),
        "Luffy- OP01-001",
        "a dash with no space before it isn't a suffix"
    );
    assert_eq!(clean_name("Luffy - OP01-001"), "Luffy");
}
