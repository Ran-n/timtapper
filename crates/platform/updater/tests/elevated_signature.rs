/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:34:18.239263
+ Revised: 	2026/12/15 11:36:57.066818
*/

//! The elevated helper's signature checks, run without elevation on a scratch program: the release's signature must
//! be by a trusted key, for exactly this version, file and bytes; anything else is refused and the program kept.

#![cfg(windows)]

#[path = "support/scratch.rs"]
mod scratch;

use scratch::{NEW, Scratch, UPDATE, refused};
use timtapper_updater::install::Request;
use timtapper_updater::signature::SecretKey;
use timtapper_updater::signature::hashes;
use timtapper_updater::target::Asset;

#[test]
fn a_signature_by_no_trusted_key_is_refused() {
    let scratch = Scratch::new();
    let stranger = SecretKey::generate().expect("a key").public();
    refused(&scratch, &scratch.genuine(), &scratch.exe, &[stranger]);
}

#[test]
fn bytes_other_than_the_signed_ones_are_refused() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    std::fs::write(&scratch.download, b"tampered after the check").expect("tamper");
    let tampered = hashes::of(b"tampered after the check").blake3;
    let request = Request {
        blake3: tampered,
        ..scratch.genuine()
    };
    refused(&scratch, &request, &scratch.exe, &keys);
}

#[test]
fn bytes_that_differ_from_the_checked_hash_are_refused() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    std::fs::write(&scratch.download, b"changed after the app checked it").expect("change");
    refused(&scratch, &scratch.genuine(), &scratch.exe, &keys);
}

#[test]
fn a_signature_for_another_version_is_refused() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    let file = Asset::WindowsPortable.file_name(UPDATE);
    let request = Request {
        signature: scratch.signature("1.7.1", &file, NEW),
        ..scratch.genuine()
    };
    refused(&scratch, &request, &scratch.exe, &keys);
}

#[test]
fn an_unreadable_signature_is_refused() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    let request = Request {
        signature: "not a signature file".into(),
        ..scratch.genuine()
    };
    refused(&scratch, &request, &scratch.exe, &keys);
}

#[test]
fn a_missing_download_is_refused_and_the_program_kept() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    std::fs::remove_file(&scratch.download).expect("gone");
    refused(&scratch, &scratch.genuine(), &scratch.exe, &keys);
}
