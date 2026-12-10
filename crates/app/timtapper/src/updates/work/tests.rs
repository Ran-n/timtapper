/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 21:51:23.999563
+ Revised: 	2026/12/10 21:51:23.999563
*/

//! Deleting a download once it is placed, and keeping one handed to Android's installer.

use super::*;

fn download(dir: &std::path::Path) -> PathBuf {
    let file = dir.join("timtapper-update-1.apk");
    std::fs::write(&file, b"apk").expect("download");
    file
}

#[test]
fn a_download_handed_to_android_stays_for_its_installer_to_read() {
    let dir = tempfile::tempdir().expect("dir");
    let file = download(dir.path());
    discard(&file, &Ok(Installed::HandedOver));
    assert!(file.is_file());
}

#[test]
fn a_placed_or_refused_download_is_deleted() {
    let dir = tempfile::tempdir().expect("dir");
    let file = download(dir.path());
    discard(&file, &Ok(Installed::Replaced(dir.path().join("timtapper.exe"))));
    assert!(!file.exists());
    let file = download(dir.path());
    discard(
        &file,
        &Err(UpdateError::Checksum {
            version: "1.6.0".into(),
        }),
    );
    assert!(!file.exists());
}

#[test]
fn a_download_already_gone_is_no_error() {
    let dir = tempfile::tempdir().expect("dir");
    discard(
        &dir.path().join("gone.apk"),
        &Ok(Installed::Replaced(dir.path().join("timtapper.exe"))),
    );
}
