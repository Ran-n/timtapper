/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 19:20:00.000000
+ Revised: 	2026/12/15 20:05:53.057578
*/

//! Pinning the folder the helper writes in: a link or a junction anywhere on its path is refused, and a plain path
//! is pinned. Windows only, as the helper is.

use std::path::Path;

use super::pin_folder;

/// A junction at `link` to `target`, made as `mklink /J` makes one (no administrator rights needed).
pub(in crate::install::elevated) fn junction(link: &Path, target: &Path) {
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .status()
        .expect("cmd runs");
    assert!(made.success(), "mklink /J made the junction");
}

#[test]
fn a_plain_folder_on_a_plain_path_is_pinned() {
    let dir = tempfile::tempdir().expect("folder");
    let folder = dir.path().join("downloads");
    std::fs::create_dir(&folder).expect("folder");
    assert!(pin_folder(&folder).is_ok(), "no link anywhere on the path");
}

#[test]
fn a_junction_above_the_folder_is_refused() {
    let dir = tempfile::tempdir().expect("folder");
    let real = dir.path().join("real");
    std::fs::create_dir_all(real.join("downloads")).expect("folders");
    let link = dir.path().join("link");
    junction(&link, &real);
    let through = link.join("downloads");
    assert!(
        pin_folder(&through).is_err(),
        "a folder reached through a junction is refused, though the folder itself is plain"
    );
}

#[test]
fn a_junction_higher_up_is_refused_however_deep_the_folder() {
    let dir = tempfile::tempdir().expect("folder");
    let real = dir.path().join("real");
    std::fs::create_dir_all(real.join("a").join("b")).expect("folders");
    let link = dir.path().join("link");
    junction(&link, &real);
    assert!(pin_folder(&link.join("a").join("b")).is_err());
}

#[test]
fn a_path_with_a_parent_step_is_refused_even_to_a_plain_folder() {
    let dir = tempfile::tempdir().expect("folder");
    let folder = dir.path().join("downloads");
    std::fs::create_dir(&folder).expect("folder");
    let written_as = dir.path().join("downloads").join("..").join("downloads");
    assert!(
        pin_folder(&written_as).is_err(),
        "a `..` is refused: each folder of the path is checked as written, none skipped"
    );
}
