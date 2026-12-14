/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 17:39:13.590514
+ Revised: 	2026/12/14 19:39:50.777055
*/

//! The appended-assets reader against exe stand-ins written as the build script writes them.

use std::{fmt::Write as _, io::Write, path::PathBuf};

use super::*;

/// An exe stand-in with `files` appended as the build script appends them.
fn appended(dir: &Path, files: &[(&str, &[u8])]) -> PathBuf {
    let path = dir.join("app.exe");
    let mut data = b"MZ the program itself".to_vec();
    let mut index = String::new();
    for (name, bytes) in files {
        writeln!(index, "{name}\t{}\t{}", data.len(), bytes.len()).expect("a string takes it");
        data.extend_from_slice(bytes);
    }
    let offset = data.len() as u64;
    data.extend_from_slice(index.as_bytes());
    data.extend_from_slice(&offset.to_le_bytes());
    data.extend_from_slice(&(index.len() as u64).to_le_bytes());
    data.extend_from_slice(MAGIC);
    File::create(&path)
        .and_then(|mut f| f.write_all(&data))
        .expect("written");
    path
}

#[test]
fn appended_files_are_read_back_by_name() {
    let dir = tempfile::tempdir().expect("scratch");
    let exe = appended(
        dir.path(),
        &[("shared-dxh1.css", b"body{}"), ("leaders-dxh2/OP01-001.webp", b"RIFF")],
    );
    let bundle = Bundle::open(&exe).expect("readable").expect("appended");
    assert_eq!(bundle.read("shared-dxh1.css").expect("read"), Some(b"body{}".to_vec()));
    assert_eq!(
        bundle.read("leaders-dxh2/OP01-001.webp").expect("read"),
        Some(b"RIFF".to_vec())
    );
    assert_eq!(bundle.read("missing.css").expect("read"), None);
}

#[test]
fn files_come_from_the_exe_opened_even_after_an_update_takes_its_path() {
    let dir = tempfile::tempdir().expect("scratch");
    let exe = appended(dir.path(), &[("shared-dxh1.css", b"body{}")]);
    let bundle = Bundle::open(&exe).expect("readable").expect("appended");
    // the updater's swap: the running program moved aside, the new one put at its path
    std::fs::rename(&exe, dir.path().join("app.exe.old")).expect("moved aside");
    std::fs::write(&exe, b"MZ a newer program, laid out differently").expect("the new program");
    assert_eq!(bundle.read("shared-dxh1.css").expect("read"), Some(b"body{}".to_vec()));
}

#[test]
fn an_exe_without_appended_assets_has_none() {
    let dir = tempfile::tempdir().expect("scratch");
    let plain = dir.path().join("plain.exe");
    std::fs::write(&plain, b"MZ just a program, longer than a trailer").expect("written");
    assert_eq!(Bundle::open(&plain).expect("readable"), None);
    let tiny = dir.path().join("tiny.exe");
    std::fs::write(&tiny, b"MZ").expect("written");
    assert_eq!(Bundle::open(&tiny).expect("readable"), None);
}

#[test]
fn a_damaged_index_is_an_error_not_a_guess() {
    let dir = tempfile::tempdir().expect("scratch");
    let exe = appended(dir.path(), &[("a.css", b"x")]);
    let mut data = std::fs::read(&exe).expect("read");
    let at = data.len() - 24;
    data[at..at + 8].copy_from_slice(&u64::MAX.to_le_bytes());
    std::fs::write(&exe, &data).expect("written");
    assert!(Bundle::open(&exe).is_err(), "an index offset past the file");
    assert!(parse("a.css\t5\n", 10).is_err(), "a line without its length");
    assert!(parse("a.css\t5\t9\n", 10).is_err(), "a file running into the index");
    assert!(parse("a.css\tfive\t1\n", 10).is_err(), "an offset that isn't a number");
}

#[test]
fn only_asset_urls_are_looked_up() {
    assert_eq!(read("/elsewhere/a.css"), None);
    assert_eq!(
        read("/assets/none-in-a-test-build.css"),
        None,
        "a test exe carries none"
    );
}
