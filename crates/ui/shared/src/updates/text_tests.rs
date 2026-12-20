/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:24:01.142668
+ Revised: 	2026/12/20 02:58:46.640429
*/

//! The short reasons the updater sends that have a sentence of their own read as it: the fixed wordings
//! (`EXACT`) and the ones with a detail after them (`WITH_DETAIL`, the sentence without the detail). A reason outside
//! both lists falls back to the generic sentence, which only points at the log. That is by design for a reason made of
//! a system's error or a path (an I/O, JNI or installer message), which is not a wording the app can translate; a
//! reason the updater sends with a fixed wording must be listed here. The translator here is the identity, so a
//! sentence reads as its English key.

use super::reason_text;

/// The English wording of the device's generic sentence.
const GENERIC: &str = "this device reported an error (the details are in the log)";

/// Reasons the updater sends as they are: each reads as itself.
const EXACT: &[&str] = &[
    "the check crashed",
    "the download stopped",
    "the download was cancelled",
    "the download was too slow",
    "the file was too large",
    "the answer was too large",
    "the request timed out",
    "the server couldn't be found",
    "the connection failed",
    "the server didn't use HTTPS",
    "the secure connection failed",
    "no permission",
    "the update failed with administrator rights",
    "the update with administrator rights took too long, and may still finish on its own: restart timtapper later",
    "the folder isn't writable",
    "the update changed after it was checked",
    "the checksum file is too short",
    "the checksum file holds no BLAKE3 hash",
    "the system names no cache folder",
];

/// Reasons with a detail after their wording (a path, a system error, a field's name, a version), and the sentence each
/// reads as. A reason with no sentence of its own would show the generic one.
const WITH_DETAIL: &[(&str, &str)] = &[
    ("the server answered 503", "the server answered 503"),
    (
        "the file couldn't be saved (the file is locked: busy)",
        "the file couldn't be saved",
    ),
    (
        "allow timtapper to install apps, then try again",
        "allow Timtapper to install apps, then try again",
    ),
    (
        "a key is 64 hex digits; this one isn't",
        "the built-in key is malformed",
    ),
    ("not an Ed25519 public key", "the built-in key is malformed"),
    (
        "no cache folder: the system refused the call",
        "the system names no cache folder",
    ),
    (
        "the answer couldn't be read (expected value at line 1 column 1)",
        "the release's answer couldn't be read",
    ),
    ("the answer has no assets", "the release's answer couldn't be read"),
    ("the tag 2.0 isn't a version", "the release's answer couldn't be read"),
    (
        "no thread for the check (a thread failed)",
        "the update check couldn't start",
    ),
];

fn english(text: &str) -> String {
    text.to_owned()
}

#[test]
fn every_short_reason_the_updater_sends_reads_as_its_own_sentence() {
    for reason in EXACT {
        assert_eq!(reason_text(reason, &english), *reason, "{reason}");
    }
}

#[test]
fn every_reason_with_a_detail_reads_as_its_sentence_without_the_detail() {
    for (reason, sentence) in WITH_DETAIL {
        assert_eq!(reason_text(reason, &english), *sentence, "{reason}");
    }
}

#[test]
fn a_reason_the_screen_does_not_know_reads_as_the_generic_sentence() {
    assert_eq!(reason_text("something no build sends", &english), GENERIC);
}
