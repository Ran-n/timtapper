/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:08.123382
+ Revised: 	2026/12/06 02:32:20.533226
*/

//! Both hashes a release file is checked by, computed in one pass: BLAKE3 (the published `.b3` and the trusted
//! comment) and BLAKE2b-512 (what minisign's prehashed signature signs).

use blake2::{Blake2b512, Digest};

/// Feeds bytes to both hashes at once.
#[derive(Default)]
pub struct Hashes {
    blake3: blake3::Hasher,
    blake2b: Blake2b512,
}

/// The finished hashes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digests {
    /// BLAKE3, lowercase hex.
    pub blake3: String,
    /// BLAKE2b-512.
    pub blake2b: [u8; 64],
}

impl Hashes {
    /// Adds `bytes` to both.
    pub fn update(&mut self, bytes: &[u8]) {
        self.blake3.update(bytes);
        self.blake2b.update(bytes);
    }

    /// Both hashes of everything fed.
    #[must_use]
    pub fn finish(self) -> Digests {
        Digests {
            blake3: self.blake3.finalize().to_hex().to_string(),
            blake2b: self.blake2b.finalize().into(),
        }
    }
}

/// Both hashes of `bytes`.
#[must_use]
pub fn of(bytes: &[u8]) -> Digests {
    let mut hashes = Hashes::default();
    hashes.update(bytes);
    hashes.finish()
}

/// The hash in a `.b3` file: the first 64 characters of its first line, which must be hex (either case); returned
/// lowercase.
///
/// # Errors
/// A sentence naming what is wrong with it.
pub fn parse_b3(text: &str) -> Result<String, String> {
    let line = text.lines().next().unwrap_or_default();
    let hash = line.get(..64).ok_or("the checksum file is too short")?;
    if !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("the checksum file holds no BLAKE3 hash".into());
    }
    Ok(hash.to_ascii_lowercase())
}

/// A `.b3` file's text for `name`: one `b3sum` line.
#[must_use]
pub fn b3_line(blake3: &str, name: &str) -> String {
    format!("{blake3}  {name}\n")
}
