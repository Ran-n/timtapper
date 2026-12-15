/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 06:33:36.370475
+ Revised: 	2026/12/15 15:46:57.184702
*/

//! The Python app's settings carried over once: each platform's recorded store (`tests/fixtures/`, Español, Nord and
//! Dark, as the plugin wrote them) carries all three values; a missing store, an unreadable one, an unknown theme, a
//! second start and an install with its own choices each change nothing more.

#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use timtapper_prefs::legacy::{self, CarryOver, PYTHON_CHECKED, Store};
use timtapper_prefs::{LANGUAGE, Prefs, THEME, THEME_MODE};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// What the app knows: the three languages, two of the themes, the three modes.
fn known(key: &str, value: &str) -> bool {
    match key {
        LANGUAGE => ["en", "es", "gl"].contains(&value),
        THEME => ["gruvbox", "nord"].contains(&value),
        THEME_MODE => ["system", "light", "dark"].contains(&value),
        _ => false,
    }
}

fn fresh(dir: &Path) -> Prefs {
    Prefs::open(&dir.join("settings.json")).expect("no file yet")
}

fn values(dir: &Path) -> [Option<String>; 3] {
    let prefs = fresh(dir);
    [prefs.get(LANGUAGE), prefs.get(THEME), prefs.get(THEME_MODE)]
}

fn chosen() -> [Option<String>; 3] {
    [Some("es".into()), Some("nord".into()), Some("dark".into())]
}

#[test]
fn the_windows_store_carries_all_three() {
    let dir = tempfile::tempdir().expect("temp dir");
    let found = legacy::read_file(&fixture("python-windows.json"));
    let outcome = legacy::carry_over(&mut fresh(dir.path()), found, &known);
    assert_eq!(
        outcome,
        CarryOver::Carried {
            saved: vec![LANGUAGE, THEME, THEME_MODE],
            skipped: vec![]
        }
    );
    assert_eq!(values(dir.path()), chosen());
    assert_eq!(fresh(dir.path()).get(PYTHON_CHECKED).as_deref(), Some("1"));
}

#[test]
fn the_android_store_carries_all_three() {
    let dir = tempfile::tempdir().expect("temp dir");
    let found = legacy::read_file(&fixture("python-android.xml"));
    legacy::carry_over(&mut fresh(dir.path()), found, &known);
    assert_eq!(values(dir.path()), chosen());
}

#[test]
fn the_web_store_s_values_are_json_strings() {
    assert_eq!(legacy::from_web_value("\"es\"").as_deref(), Some("es"));
    assert_eq!(legacy::from_web_value("true"), None);
}

#[test]
fn a_missing_store_changes_nothing_but_is_not_looked_for_again() {
    let dir = tempfile::tempdir().expect("temp dir");
    let found = legacy::read_file(&dir.path().join("shared_preferences.json"));
    assert_eq!(found, Ok(None));
    assert_eq!(
        legacy::carry_over(&mut fresh(dir.path()), found, &known),
        CarryOver::NoStore
    );
    assert_eq!(values(dir.path()), [None, None, None]);
    assert!(!legacy::wanted(&fresh(dir.path())));
}

#[test]
fn an_unreadable_store_changes_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let broken = dir.path().join("shared_preferences.json");
    std::fs::write(&broken, "{not json").expect("written");
    let found = legacy::read_file(&broken);
    assert!(found.is_err(), "{found:?}");
    let outcome = legacy::carry_over(&mut fresh(dir.path()), found, &known);
    assert!(matches!(outcome, CarryOver::Unreadable(_)), "{outcome:?}");
    assert_eq!(values(dir.path()), [None, None, None]);
    assert!(legacy::wanted(&fresh(dir.path())), "a later start still looks");
}

#[test]
fn a_store_read_at_a_later_start_is_carried_after_an_unreadable_first_look() {
    let dir = tempfile::tempdir().expect("temp dir");
    let broken = dir.path().join("shared_preferences.json");
    std::fs::write(&broken, "{not json").expect("written");
    let first = legacy::carry_over(&mut fresh(dir.path()), legacy::read_file(&broken), &known);
    assert!(matches!(first, CarryOver::Unreadable(_)), "{first:?}");
    std::fs::write(&broken, r#"{"flutter.timtapper.lang":"gl"}"#).expect("written");
    let second = legacy::carry_over(&mut fresh(dir.path()), legacy::read_file(&broken), &known);
    assert!(matches!(second, CarryOver::Carried { .. }), "{second:?}");
    assert_eq!(values(dir.path())[0].as_deref(), Some("gl"));
}

#[test]
fn an_unknown_theme_is_skipped_and_the_rest_carried() {
    let dir = tempfile::tempdir().expect("temp dir");
    let found = Ok(Some(
        [
            ("flutter.timtapper.lang", "gl"),
            ("flutter.timtapper.palette", "sepia"),
            ("flutter.timtapper.theme", "light"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .into(),
    ));
    let outcome = legacy::carry_over(&mut fresh(dir.path()), found, &known);
    assert_eq!(
        outcome,
        CarryOver::Carried {
            saved: vec![LANGUAGE, THEME_MODE],
            skipped: vec![(THEME, "sepia".to_owned())]
        }
    );
    assert_eq!(values(dir.path()), [Some("gl".into()), None, Some("light".into())]);
}

#[test]
fn a_second_start_never_looks_again() {
    let dir = tempfile::tempdir().expect("temp dir");
    legacy::carry_over(&mut fresh(dir.path()), Ok(None), &known);
    let found = legacy::read_file(&fixture("python-windows.json"));
    assert_eq!(
        legacy::carry_over(&mut fresh(dir.path()), found, &known),
        CarryOver::AlreadyDone
    );
    assert_eq!(values(dir.path()), [None, None, None]);
}

#[test]
fn a_finished_install_with_its_own_choices_is_not_read_again() {
    let dir = tempfile::tempdir().expect("temp dir");
    fresh(dir.path()).set(THEME, "gruvbox").expect("saved");
    fresh(dir.path()).set(PYTHON_CHECKED, legacy::DONE).expect("marker");
    let found = legacy::read_file(&fixture("python-windows.json"));
    assert_eq!(
        legacy::carry_over(&mut fresh(dir.path()), found, &known),
        CarryOver::AlreadyDone
    );
    assert_eq!(values(dir.path()), [None, Some("gruvbox".into()), None]);
}

#[test]
fn an_install_without_a_marker_keeps_its_own_choice_and_carries_the_rest() {
    // a run that saved a choice but left no marker (its own marker write failed too) carries again: only the marker
    // decides, and a value already saved is never overwritten
    let dir = tempfile::tempdir().expect("temp dir");
    fresh(dir.path()).set(THEME, "gruvbox").expect("saved");
    let found = legacy::read_file(&fixture("python-windows.json"));
    assert_eq!(
        legacy::carry_over(&mut fresh(dir.path()), found, &known),
        CarryOver::Carried {
            saved: vec![LANGUAGE, THEME_MODE],
            skipped: vec![]
        }
    );
    assert_eq!(
        values(dir.path()),
        [Some("es".into()), Some("gruvbox".into()), Some("dark".into())]
    );
}

#[test]
fn values_that_cannot_be_saved_are_reported() {
    let dir = tempfile::tempdir().expect("temp dir");
    // a folder where the settings file should be: every write fails
    let blocked = dir.path().join("settings.json");
    std::fs::create_dir(&blocked).expect("folder made");
    let mut prefs = Prefs::empty(&blocked);
    let found = legacy::read_file(&fixture("python-windows.json"));
    let outcome = legacy::carry_over(&mut prefs, found, &known);
    assert!(matches!(outcome, CarryOver::SaveFailed(_)), "{outcome:?}");
}

/// A store that refuses one key, and keeps the others in memory.
struct Refusing {
    values: BTreeMap<String, String>,
    refuse: &'static str,
}

impl legacy::Store for Refusing {
    fn get(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        if key == self.refuse {
            return Err(format!("{key} refused"));
        }
        self.values.insert(key.into(), value.into());
        Ok(())
    }
}

#[test]
fn a_value_that_cannot_be_saved_is_not_marked_done_so_the_next_start_tries_again() {
    let mut store = Refusing {
        values: BTreeMap::new(),
        refuse: THEME,
    };
    let found = legacy::read_file(&fixture("python-windows.json"));
    let outcome = legacy::carry_over(&mut store, found, &known);
    assert_eq!(outcome, CarryOver::SaveFailed("theme refused".into()));
    assert_eq!(store.get(PYTHON_CHECKED).as_deref(), Some(legacy::PENDING), "not done");
    assert_eq!(
        store.get(LANGUAGE).as_deref(),
        Some("es"),
        "the value saved before it stays"
    );
    // the next start, with the store writable again, saves what is missing and keeps what is saved
    store.refuse = "";
    store.set(LANGUAGE, "gl").expect("a choice made in between");
    let found = legacy::read_file(&fixture("python-windows.json"));
    let outcome = legacy::carry_over(&mut store, found, &known);
    assert_eq!(
        outcome,
        CarryOver::Carried {
            saved: vec![THEME, THEME_MODE],
            skipped: vec![]
        }
    );
    assert_eq!(
        store.get(LANGUAGE).as_deref(),
        Some("gl"),
        "a choice is never overwritten"
    );
    assert_eq!(store.get(PYTHON_CHECKED).as_deref(), Some(legacy::DONE));
}

#[test]
fn a_marker_that_cannot_be_saved_is_reported() {
    let mut store = Refusing {
        values: BTreeMap::new(),
        refuse: PYTHON_CHECKED,
    };
    let found = legacy::read_file(&fixture("python-windows.json"));
    let outcome = legacy::carry_over(&mut store, found, &known);
    assert!(matches!(outcome, CarryOver::SaveFailed(_)), "{outcome:?}");
    assert_eq!(store.get(THEME).as_deref(), Some("nord"));
}

#[test]
fn a_missing_store_whose_marker_cannot_be_saved_is_reported_too() {
    let mut store = Refusing {
        values: BTreeMap::new(),
        refuse: PYTHON_CHECKED,
    };
    let outcome = legacy::carry_over(&mut store, Ok(None), &known);
    assert!(matches!(outcome, CarryOver::SaveFailed(_)), "{outcome:?}");
}

#[test]
fn xml_entities_and_empty_values_are_read() {
    let text =
        "<map><string name=\"flutter.a\">R&amp;D &#233;&#x41;&bogus;</string><string name=\"flutter.b\" /></map>";
    let values = legacy::from_xml(text).expect("a settings file");
    assert_eq!(values.get("flutter.a").map(String::as_str), Some("R&D éA&bogus;"));
    assert_eq!(values.get("flutter.b").map(String::as_str), Some(""));
    assert!(legacy::from_xml("<html/>").is_err());
}

#[test]
fn a_truncated_xml_settings_file_is_refused_not_carried_over() {
    let cut_short = r#"<map><string name="flutter.lang">es</string><string name="flutter.theme">da"#;
    assert!(
        legacy::from_xml(cut_short).is_err(),
        "a file with no </map> is cut short"
    );
    let whole = r#"<map><string name="flutter.lang">es</string></map>"#;
    assert_eq!(legacy::from_xml(whole).expect("whole").len(), 1);
}

#[test]
fn json_values_that_are_not_text_are_left_out() {
    let values = legacy::from_json(r#"{"flutter.a":"x","flutter.n":3,"flutter.l":["y"]}"#).expect("an object");
    assert_eq!(values.len(), 1);
    assert!(legacy::from_json("[1]").is_err());
}

#[test]
fn androids_xml_entities_read_as_their_characters() {
    let xml =
        r#"<map><string name="flutter.x">&lt;a&gt; &amp; &quot;b&quot; &apos;c&apos; &#233; &#xE9;</string></map>"#;
    let values = legacy::from_xml(xml).expect("reads");
    assert_eq!(values.get("flutter.x").map(String::as_str), Some("<a> & \"b\" 'c' é é"));
}

#[test]
fn a_store_that_is_a_folder_is_unreadable_not_missing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let found = legacy::read_file(dir.path());
    assert!(found.is_err(), "{found:?}");
}

/// A store that refuses every key in `refuse`, and keeps the others in memory.
struct RefusingSome {
    values: BTreeMap<String, String>,
    refuse: Vec<&'static str>,
}

impl legacy::Store for RefusingSome {
    fn get(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        if self.refuse.contains(&key) {
            return Err(format!("{key} refused"));
        }
        self.values.insert(key.into(), value.into());
        Ok(())
    }
}

#[test]
fn a_failed_save_and_a_failed_marker_still_carry_the_rest_at_the_next_start() {
    // the first run saves the language, then fails on the theme and on the marker: no marker is recorded at all
    let mut store = RefusingSome {
        values: BTreeMap::new(),
        refuse: vec![THEME, PYTHON_CHECKED],
    };
    let found = legacy::read_file(&fixture("python-windows.json"));
    let outcome = legacy::carry_over(&mut store, found, &known);
    assert!(matches!(outcome, CarryOver::SaveFailed(_)), "{outcome:?}");
    assert_eq!(store.get(PYTHON_CHECKED), None, "no marker was recorded");
    assert!(
        legacy::wanted(&store),
        "with no marker the next start still carries what is missing, even though a value is saved"
    );
    // the next start, writable again: the saved language stays, the theme and mode are carried
    store.refuse.clear();
    store.set(LANGUAGE, "gl").expect("a choice made in between");
    let found = legacy::read_file(&fixture("python-windows.json"));
    let outcome = legacy::carry_over(&mut store, found, &known);
    assert_eq!(
        outcome,
        CarryOver::Carried {
            saved: vec![THEME, THEME_MODE],
            skipped: vec![]
        }
    );
    assert_eq!(
        store.get(LANGUAGE).as_deref(),
        Some("gl"),
        "a choice is never overwritten"
    );
    assert_eq!(store.get(PYTHON_CHECKED).as_deref(), Some(legacy::DONE));
    assert!(!legacy::wanted(&store), "once done, later starts never look again");
}

#[test]
fn a_pending_marker_carries_again_and_a_done_one_does_not() {
    let mut store = RefusingSome {
        values: BTreeMap::new(),
        refuse: vec![],
    };
    store.set(PYTHON_CHECKED, legacy::PENDING).expect("marker");
    assert!(legacy::wanted(&store));
    store.set(PYTHON_CHECKED, legacy::DONE).expect("marker");
    assert!(!legacy::wanted(&store));
}
