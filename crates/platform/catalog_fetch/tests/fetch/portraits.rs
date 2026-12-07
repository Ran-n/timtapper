/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:21.685344
+ Revised: 	2026/12/05 22:26:55.013118
*/

//! The portrait folder: whole files or none, and no file outside it.

use timtapper_catalog_fetch::{DirPortraits, PortraitFolder};

#[test]
fn a_saved_portrait_is_there_whole_and_others_are_not() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(&dir.path().join("leaders")).expect("created");
    assert!(!portraits.has("OP01-001"));
    portraits.save("OP01-001", b"webp").expect("saved");
    assert!(portraits.has("OP01-001"));
    assert_eq!(portraits.read("OP01-001").as_deref(), Some(&b"webp"[..]));
    assert_eq!(portraits.read("OP01-002"), None);
}

#[test]
fn codes_that_are_no_card_codes_name_no_file() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("created");
    for code in ["../../evil", "..\\OP01-001", "OP01-001\n", "", "OP01-001/x"] {
        assert!(portraits.save(code, b"x").is_err(), "{code:?}");
        assert!(!portraits.has(code) && portraits.read(code).is_none());
    }
    assert_eq!(std::fs::read_dir(dir.path()).expect("lists").count(), 0);
}

#[test]
fn a_write_that_cant_finish_leaves_nothing_behind() {
    let dir = tempfile::tempdir().expect("dir");
    let portraits = DirPortraits::open(dir.path()).expect("created");
    std::fs::create_dir(dir.path().join("OP01-001.webp")).expect("a folder where the file would go");
    assert!(portraits.save("OP01-001", b"webp").is_err());
    assert!(
        !dir.path().join("OP01-001.webp.part").exists(),
        "the partial file is removed"
    );
    assert!(!portraits.has("OP01-001"));
}
