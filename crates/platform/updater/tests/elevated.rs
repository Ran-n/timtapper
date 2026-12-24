/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.159984
+ Revised: 	2026/12/25 00:04:28.599130
*/

//! The elevated helper's request checks, run without elevation on a scratch program: it replaces only the program that
//! runs it, only this target's asset of a newer version, and only when run by its arguments. Each refusal leaves the
//! program as it was and nothing staged behind.

#![cfg(windows)]

#[path = "support/scratch.rs"]
mod scratch;

use scratch::{NEW, OLD, Scratch, UPDATE, refused, trust};
use timtapper_updater::install::{Request, replace_checked, run_helper};
use timtapper_updater::signature::hashes;
use timtapper_updater::target::Asset;

#[test]
fn a_genuine_signed_release_replaces_the_program_and_nothing_else() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    let result = replace_checked(&scratch.genuine(), &trust(&scratch.exe, &keys));
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(std::fs::read(&scratch.exe).expect("program"), NEW);
    assert!(!scratch.staged().exists());
}

#[test]
fn a_program_other_than_the_helper_itself_is_refused() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    let other = scratch.download.with_file_name("elsewhere.exe");
    std::fs::write(&other, OLD).expect("other");
    refused(&scratch, &scratch.genuine(), &other, &keys);
}

#[test]
fn a_file_that_is_not_this_targets_asset_is_refused() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    let setup = Asset::WindowsSetup.file_name(UPDATE);
    let request = Request {
        file: setup.clone(),
        signature: scratch.signature(UPDATE, &setup, NEW),
        ..scratch.genuine()
    };
    refused(&scratch, &request, &scratch.exe, &keys);
}

#[test]
fn a_version_not_newer_than_the_running_one_is_refused() {
    let scratch = Scratch::new();
    let keys = [scratch.signer.public()];
    let same = "1.6.0";
    let file = Asset::WindowsPortable.file_name(same);
    let request = Request {
        version: same.into(),
        file: file.clone(),
        signature: scratch.signature(same, &file, NEW),
        ..scratch.genuine()
    };
    refused(&scratch, &request, &scratch.exe, &keys);
}

#[test]
fn the_helper_by_its_arguments_refuses_a_program_that_is_not_its_own_and_says_why() {
    let scratch = Scratch::new();
    std::fs::write(
        format!("{}.minisig", scratch.download.display()),
        scratch.genuine().signature,
    )
    .expect("the sidecar");
    let args = [
        scratch.exe.display().to_string(),
        scratch.download.display().to_string(),
        hashes::of(NEW).blake3,
        UPDATE.into(),
        Asset::WindowsPortable.file_name(UPDATE),
    ];
    assert_eq!(run_helper(&args), 1, "refused with the failure exit code");
    assert_eq!(std::fs::read(&scratch.exe).expect("program"), OLD);
    // beside the program that ran (this test's), never in the download's folder, which is the person's to turn into a link
    let name = scratch
        .download
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let report = std::env::current_exe()
        .expect("this test")
        .with_file_name(format!("{name}.helper.txt"));
    let text = std::fs::read_to_string(&report).expect("reported");
    std::fs::remove_file(&report).expect("removed");
    assert!(!scratch.download.with_file_name(format!("{name}.helper.txt")).exists());
    assert!(text.contains("isn't the program that runs the helper"), "{text}");
}
