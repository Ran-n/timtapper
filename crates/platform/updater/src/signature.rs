/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:07.936716
+ Revised: 	2026/12/21 11:38:11.605545
*/

//! Release keys and the proof every update carries: a signature in minisign's format over the file's BLAKE2b-512
//! hash, whose trusted comment states the version, the file name and its BLAKE3 hash ([`minisign`]), both hashes
//! computed in one pass ([`hashes`]).
//!
//! Two public keys are built in ([`RELEASE_KEYS`]): the first signs every release, the second is the backup kept
//! apart, for a lost or stolen first one. A key's ID is the first 8 bytes of the BLAKE3 hash of the public key, so it
//! needs no storing; it proves nothing (anyone can copy it), only the signatures do.

pub mod hashes;
pub mod minisign;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{SigningKey, VerifyingKey};

/// The release public keys, hex, the signing key first, then the backup.
pub const RELEASE_KEYS: [&str; 2] = [
    "af8fe0dab4e1b4ede8a13d8c8282889b3a4e16b0a78c46acb29b46dcdf870943",
    "69376eec9ff97dff3dac0804c7a5ecd0f65e7c8ea791e174c4bf6aaa65bd78ca",
];

/// A key that can't be used, and why.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KeyError {
    /// Not 64 hex digits (32 bytes).
    #[error("a key is 64 hex digits; this one isn't")]
    NotHex,
    /// 32 bytes that aren't an Ed25519 public key.
    #[error("not an Ed25519 public key")]
    NotAKey,
}

/// A public key the updater trusts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicKey(pub VerifyingKey);

impl PublicKey {
    /// The key from its hex form (what [`RELEASE_KEYS`] holds).
    ///
    /// # Errors
    /// [`KeyError`] when `text` isn't 64 hex digits of an Ed25519 key.
    pub fn from_hex(text: &str) -> Result<Self, KeyError> {
        let bytes: [u8; 32] = from_hex(text.trim())
            .and_then(|b| b.try_into().ok())
            .ok_or(KeyError::NotHex)?;
        VerifyingKey::from_bytes(&bytes)
            .map(Self)
            .map_err(|_| KeyError::NotAKey)
    }

    /// The first 8 bytes of the BLAKE3 hash of the key.
    #[must_use]
    pub fn id(&self) -> [u8; 8] {
        let hash = blake3::hash(self.0.as_bytes());
        let mut id = [0; 8];
        id.copy_from_slice(&hash.as_bytes()[..8]);
        id
    }

    /// Hex, as [`RELEASE_KEYS`] holds it.
    #[must_use]
    pub fn to_hex(&self) -> String {
        to_hex(self.0.as_bytes())
    }

    /// minisign's form: base64 of "Ed", the key ID and the key (what `minisign -P` takes).
    #[must_use]
    pub fn to_minisign(&self) -> String {
        let mut bytes = b"Ed".to_vec();
        bytes.extend_from_slice(&self.id());
        bytes.extend_from_slice(self.0.as_bytes());
        STANDARD.encode(bytes)
    }
}

/// The keys built into the app, or the one a debug build's `TIMTAPPER_UPDATE_KEY` names instead (tests only), read at
/// run time, else as the build was compiled with it (an Android app gets no environment).
///
/// # Errors
/// [`KeyError`] when a built-in key is malformed (a test checks they never are).
pub fn trusted_keys() -> Result<Vec<PublicKey>, KeyError> {
    #[cfg(debug_assertions)]
    if let Some(key) = std::env::var("TIMTAPPER_UPDATE_KEY")
        .ok()
        .or_else(|| option_env!("TIMTAPPER_UPDATE_KEY").map(str::to_owned))
    {
        return Ok(vec![PublicKey::from_hex(&key)?]);
    }
    built_in_keys()
}

/// The keys the elevated helper checks a release with: never one from the environment, which a user can set for the
/// administrator's copy too, so only what is compiled into the program. That is the built-in keys, or in a debug build
/// the `TIMTAPPER_UPDATE_KEY` it was compiled with (the all-users update test's; a release build has none).
///
/// # Errors
/// [`KeyError`] when a key is malformed.
pub fn helper_keys() -> Result<Vec<PublicKey>, KeyError> {
    helper_keys_from(if cfg!(debug_assertions) {
        option_env!("TIMTAPPER_UPDATE_KEY")
    } else {
        None
    })
}

/// [`helper_keys`] given the compiled-in test key, if any.
fn helper_keys_from(compiled: Option<&str>) -> Result<Vec<PublicKey>, KeyError> {
    match compiled {
        Some(key) => Ok(vec![PublicKey::from_hex(key)?]),
        None => built_in_keys(),
    }
}

/// The keys compiled into the program, and no other: what a release is checked against outside a debug build's
/// override (`timtapper-sign verify` uses these unless it is told another key).
///
/// # Errors
/// [`KeyError`] when a built-in key is malformed (a test checks they never are).
pub fn built_in_keys() -> Result<Vec<PublicKey>, KeyError> {
    RELEASE_KEYS.iter().map(|k| PublicKey::from_hex(k)).collect()
}

/// A secret release key: 32 bytes kept as one line of hex, so it fits a password manager and can be piped in.
pub struct SecretKey(SigningKey);

impl SecretKey {
    /// A new random key.
    ///
    /// # Errors
    /// The system's random source failed.
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed)?;
        Ok(Self(SigningKey::from_bytes(&seed)))
    }

    /// The key from its hex line (surrounding whitespace ignored, as a pasted or piped key has it).
    ///
    /// # Errors
    /// [`KeyError::NotHex`] when it isn't 64 hex digits.
    pub fn from_hex(text: &str) -> Result<Self, KeyError> {
        let bytes: [u8; 32] = from_hex(text.trim())
            .and_then(|b| b.try_into().ok())
            .ok_or(KeyError::NotHex)?;
        Ok(Self(SigningKey::from_bytes(&bytes)))
    }

    /// The hex line to store.
    #[must_use]
    pub fn to_hex(&self) -> String {
        to_hex(&self.0.to_bytes())
    }

    /// Its public key.
    #[must_use]
    pub fn public(&self) -> PublicKey {
        PublicKey(self.0.verifying_key())
    }

    pub(crate) fn signing_key(&self) -> &SigningKey {
        &self.0
    }
}

/// Lowercase hex of `bytes`.
#[must_use]
pub fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// The bytes of hex `text` (either case), or `None` when it isn't hex.
#[must_use]
pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helper_trusts_a_compiled_in_test_key_instead_of_the_release_keys_else_only_those() {
        let built_in = built_in_keys().expect("valid");
        assert_eq!(helper_keys_from(None), Ok(built_in));
        let test_key = PublicKey::from_hex(RELEASE_KEYS[1]).expect("valid");
        assert_eq!(helper_keys_from(Some(RELEASE_KEYS[1])), Ok(vec![test_key]));
        assert!(helper_keys_from(Some("not hex")).is_err());
    }
}
