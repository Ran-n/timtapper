/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:43.263006
+ Revised: 	2026/12/25 00:04:28.568663
*/

//! What the helper reads, its signature and the download: a plain file, refused past its limit.

use super::read_capped;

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
fn a_folder_or_a_link_is_not_read() {
    let dir = tempfile::tempdir().expect("folder");
    let folder = dir.path().join("folder");
    std::fs::create_dir(&folder).expect("folder");
    let link = dir.path().join("link");
    super::pinned::tests::junction(&link, &folder);
    assert!(read_capped(&folder, 1024).is_err());
    assert!(read_capped(&link, 1024).is_err());
}
