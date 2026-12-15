/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:43.263006
+ Revised: 	2026/12/15 15:46:43.263006
*/

//! The caps on what the helper reads: its signature and the download it copies, each refused past its limit.

use super::{copy_capped, read_capped};

#[test]
fn a_signature_over_its_cap_is_refused_and_one_at_the_cap_is_read() {
    let dir = tempfile::tempdir().expect("folder");
    let file = dir.path().join("release.minisig");
    std::fs::write(&file, b"12345").expect("written");
    assert!(read_capped(&file, 4).is_err(), "five bytes over a cap of four");
    assert_eq!(
        read_capped(&file, 5).ok(),
        Some(b"12345".to_vec()),
        "at the cap is read"
    );
}

#[test]
fn a_missing_signature_is_an_error_not_an_empty_one() {
    let dir = tempfile::tempdir().expect("folder");
    assert!(read_capped(&dir.path().join("absent.minisig"), 1024).is_err());
}

#[test]
fn a_download_over_its_cap_is_refused_and_one_at_the_cap_is_copied() {
    let dir = tempfile::tempdir().expect("folder");
    let source = dir.path().join("download");
    std::fs::write(&source, b"12345").expect("written");
    let too_small = dir.path().join("too-small");
    assert!(copy_capped(&source, &too_small, 4).is_err(), "over the cap");
    let fitted = dir.path().join("fitted");
    assert!(copy_capped(&source, &fitted, 5).is_ok());
    assert_eq!(std::fs::read(&fitted).expect("copied"), b"12345");
}

#[test]
fn a_download_that_is_not_there_is_no_copy() {
    let dir = tempfile::tempdir().expect("folder");
    let target = dir.path().join("copy");
    assert!(copy_capped(&dir.path().join("absent"), &target, 1024).is_err());
    assert!(!target.exists(), "nothing is created for a missing source");
}
