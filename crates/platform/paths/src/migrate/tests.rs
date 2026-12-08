/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:17:33.671150
+ Revised: 	2026/12/08 16:17:33.671150
*/

//! The clean-up after a move, where a missing folder is no failure and any other error is said.

use super::{remove_empty_parents, undo};

#[test]
fn undoing_what_was_never_made_keeps_the_reason_as_it_is() {
    let tmp = tempfile::tempdir().expect("temp dir");
    assert_eq!(
        undo(&tmp.path().join("never made"), "the copy failed".into()),
        "the copy failed"
    );
}

#[test]
fn undoing_what_cant_be_removed_says_so() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let file = tmp.path().join("a file");
    std::fs::write(&file, b"x").expect("written");
    let said = undo(&file, "the copy failed".into());
    assert!(
        said.starts_with("the copy failed; ") && said.contains("couldn't be removed"),
        "{said}"
    );
}

#[test]
fn parents_already_gone_are_no_leftover() {
    let tmp = tempfile::tempdir().expect("temp dir");
    assert_eq!(
        remove_empty_parents(&tmp.path().join("gone").join("too").join("data")),
        Vec::<String>::new()
    );
}

#[test]
fn a_parent_that_cant_be_removed_is_a_leftover() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let file = tmp.path().join("not a folder");
    std::fs::write(&file, b"x").expect("written");
    let leftovers = remove_empty_parents(&file.join("data"));
    assert_eq!(leftovers.len(), 1, "{leftovers:?}");
    assert!(leftovers[0].contains("not deleted"), "{leftovers:?}");
}
