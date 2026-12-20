/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:33:40.722265
+ Revised: 	2026/12/20 02:33:40.722265
*/

//! Putting signature files in place: each is written through a temporary file of its own beside it and renamed over
//! its name, and a run that fails puts back what it had replaced.

use std::path::{Path, PathBuf};

use crate::{Refusal, refuse};

/// Puts each signature file in place: each is written to a temporary name beside its file and renamed over the
/// file's name, so a file is never half written. A failure puts back the bytes each file had before this run (or
/// removes the file when it had none), so a release never ends up with fewer signatures than it started with; one that
/// couldn't be put back is named in the refusal.
pub(crate) fn write_all(signed: &[(PathBuf, String)]) -> Result<(), Refusal> {
    let mut placed: Vec<(&Path, Option<Vec<u8>>)> = Vec::new();
    for (path, text) in signed {
        let written = snapshot(path).and_then(|before| write_one(path, text.as_bytes()).map(|()| before));
        match written {
            Ok(before) => placed.push((path, before)),
            Err(failure) => {
                let stuck = undo(&placed);
                let report = if stuck.is_empty() {
                    failure
                } else {
                    format!(
                        "{failure}; these signatures could not be put back: {}",
                        stuck.join(", ")
                    )
                };
                return Err(refuse(report));
            }
        }
    }
    Ok(())
}

/// The bytes `path` holds now, or `None` when there is no file; a file that can't be read is a failure, since its bytes
/// could not be put back.
fn snapshot(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// How many names are tried for a temporary file before giving up.
const TEMP_ATTEMPTS: u32 = 100;

/// Creates a new file beside `path`, under a name no file holds yet (`<name>.<pid>-<n>.part`): a file the person
/// already has under the plain `.part` name is never opened, overwritten or removed.
fn create_temporary(path: &Path) -> std::io::Result<(PathBuf, std::fs::File)> {
    let mut last = None;
    for attempt in 0..TEMP_ATTEMPTS {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(".{}-{attempt}.part", std::process::id()));
        let temp = PathBuf::from(name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("no free temporary name")))
}

/// Writes `bytes` into `file` and syncs them to the disk.
fn write_synced(mut file: std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Writes `bytes` to `path` through a temporary file beside it, renamed into place. A failure removes the temporary
/// file (the one this run created); one that can't be removed is named in the message.
fn write_one(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let (temp, file) = create_temporary(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let result = write_synced(file, bytes).and_then(|()| std::fs::rename(&temp, path));
    result.map_err(|e| {
        let failure = format!("{}: {e}", path.display());
        if !temp.exists() {
            return failure;
        }
        match std::fs::remove_file(&temp) {
            Ok(()) => failure,
            Err(cleanup) => format!("{failure}; {} is left behind: {cleanup}", temp.display()),
        }
    })
}

/// Puts back what each of `placed` held before this run (its bytes, or nothing: the file is removed); the ones that
/// couldn't be, with why.
fn undo(placed: &[(&Path, Option<Vec<u8>>)]) -> Vec<String> {
    placed
        .iter()
        .filter_map(|(path, before)| {
            let put_back = match before {
                Some(bytes) => write_one(path, bytes),
                None => std::fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display())),
            };
            put_back.err()
        })
        .collect()
}
