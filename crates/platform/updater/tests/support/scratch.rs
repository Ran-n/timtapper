/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:34:18.357812
+ Revised: 	2026/12/15 11:36:57.101900
*/

//! The scratch install the elevated helper's tests run against: a program file, the download beside it, a signing
//! key, and the refusal check every test shares.

use std::path::{Path, PathBuf};

use timtapper_updater::install::{Request, Trust, replace_checked};
use timtapper_updater::signature::minisign::{Statement, sign};
use timtapper_updater::signature::{PublicKey, SecretKey, hashes};
use timtapper_updater::target::Asset;

pub const OLD: &[u8] = b"the program before the update";
pub const NEW: &[u8] = b"the program after the update";
pub const RUNNING: &str = "1.6.0";
pub const UPDATE: &str = "1.7.0";

/// A scratch install: the program file, and the download beside it.
pub struct Scratch {
    pub _dir: tempfile::TempDir,
    pub exe: PathBuf,
    pub download: PathBuf,
    pub signer: SecretKey,
}

impl Scratch {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().expect("dir");
        let exe = dir.path().join("timtapper.exe");
        let download = dir.path().join("timtapper-update-1-1");
        std::fs::write(&exe, OLD).expect("program");
        std::fs::write(&download, NEW).expect("download");
        Self {
            _dir: dir,
            exe,
            download,
            signer: SecretKey::generate().expect("a key"),
        }
    }

    /// The signature a release of `version` of `file` with `bytes` would carry.
    pub fn signature(&self, version: &str, file: &str, bytes: &[u8]) -> String {
        let digests = hashes::of(bytes);
        let statement = Statement {
            version: version.into(),
            file: file.into(),
            blake3: digests.blake3,
        };
        sign(&self.signer, &digests.blake2b, &statement).expect("signed")
    }

    /// The request for the genuine release, with `signature` and the hash of `NEW`.
    pub fn request(&self, signature: String) -> Request {
        Request {
            exe: self.exe.clone(),
            download: self.download.clone(),
            blake3: hashes::of(NEW).blake3,
            version: UPDATE.into(),
            file: Asset::WindowsPortable.file_name(UPDATE),
            signature,
        }
    }

    pub fn genuine(&self) -> Request {
        let file = Asset::WindowsPortable.file_name(UPDATE);
        self.request(self.signature(UPDATE, &file, NEW))
    }

    pub fn staged(&self) -> PathBuf {
        PathBuf::from(format!("{}.staged", self.exe.display()))
    }
}

pub fn trust<'a>(me: &'a Path, keys: &'a [PublicKey]) -> Trust<'a> {
    Trust {
        me,
        keys,
        running: RUNNING,
    }
}

/// Refuses `request` under `keys` with the program at `me`, and checks the program and the staging are as they were.
pub fn refused(scratch: &Scratch, request: &Request, me: &Path, keys: &[PublicKey]) {
    let result = replace_checked(request, &trust(me, keys));
    assert!(result.is_err(), "the helper must refuse it");
    assert_eq!(
        std::fs::read(&scratch.exe).expect("program"),
        OLD,
        "the program is unchanged"
    );
    assert!(!scratch.staged().exists(), "no staged copy is left");
}
