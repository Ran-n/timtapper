/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:08.388174
+ Revised: 	2026/12/06 03:07:36.477933
*/

//! Signatures in minisign's format (<https://jedisct1.github.io/minisign/>), so anyone can check a download with
//! `minisign -Vm <file> -P <key>`. Only the prehashed mode (`ED`: the file's BLAKE2b-512 hash is signed) is written
//! or read; the legacy mode (`Ed`) is refused as unreadable.
//!
//! ```text
//! untrusted comment: signature from timtapper-sign
//! <base64 of "ED" + key ID + Ed25519 signature of the file's BLAKE2b-512 hash>
//! trusted comment: timtapper-release-v2 version:<version> file:<file name> blake3:<BLAKE3 hash>
//! <base64 of the Ed25519 signature of (the first signature + the trusted comment)>
//! ```
//!
//! The trusted comment is the release statement: signing the version and the name as well as the hash means a
//! genuine older build, or another target's, can't be served as the one offered.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signature as Ed25519, Signer};

use super::{PublicKey, SecretKey};

const UNTRUSTED: &str = "untrusted comment: ";
const TRUSTED: &str = "trusted comment: ";
const PREHASHED: &[u8; 2] = b"ED";
const LEGACY: &[u8; 2] = b"Ed";
/// What the statement starts with: the app and the format's version.
pub const STATEMENT_TAG: &str = "timtapper-release-v2";

/// What a release file's signature states about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    /// The release version, e.g. `1.6.0`.
    pub version: String,
    /// The file's name, e.g. `timtapper-1.6.0-x86_64.apk`.
    pub file: String,
    /// The file's BLAKE3 hash, lowercase hex.
    pub blake3: String,
}

impl Statement {
    /// The trusted comment's text.
    #[must_use]
    pub fn comment(&self) -> String {
        format!(
            "{STATEMENT_TAG} version:{} file:{} blake3:{}",
            self.version,
            self.file,
            self.blake3.to_ascii_lowercase()
        )
    }
}

/// Why a signature was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SignatureError {
    /// Not a prehashed minisign signature (the reason says which part).
    #[error("the signature is unreadable: {0}")]
    Unreadable(String),
    /// Well formed, but by no trusted key.
    #[error("the signature isn't by a release key")]
    NotSigned,
    /// Signed, but about another version, file or hash.
    #[error("the signature is for another file: {0}")]
    OtherStatement(String),
    /// The downloaded bytes aren't the ones signed.
    #[error("the file isn't the one signed")]
    OtherBytes,
    /// A statement with a line break can't be signed.
    #[error("a trusted comment is one line")]
    MultilineComment,
}

/// A parsed signature file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    /// The signing key's ID.
    pub key_id: [u8; 8],
    /// The signature of the file's BLAKE2b-512 hash.
    pub file_signature: [u8; 64],
    /// The trusted comment's text.
    pub comment: String,
    /// The signature of `file_signature` + `comment`.
    pub comment_signature: [u8; 64],
}

impl Signature {
    /// Reads a signature file (`\n` or `\r\n` line breaks).
    ///
    /// # Errors
    /// [`SignatureError::Unreadable`] naming the part that is wrong.
    pub fn parse(text: &str) -> Result<Self, SignatureError> {
        let unreadable = |why: &str| SignatureError::Unreadable(why.into());
        let mut lines = text.lines().map(|l| l.trim_end_matches('\r'));
        let mut next = |what: &str| lines.next().ok_or_else(|| unreadable(&format!("no {what} line")));
        if !next("untrusted comment")?.starts_with(UNTRUSTED) {
            return Err(unreadable("no untrusted comment"));
        }
        let first = decode(next("signature")?).ok_or_else(|| unreadable("the signature isn't base64"))?;
        let comment = next("trusted comment")?
            .strip_prefix(TRUSTED)
            .ok_or_else(|| unreadable("no trusted comment"))?
            .to_owned();
        let second =
            decode(next("comment signature")?).ok_or_else(|| unreadable("the comment signature isn't base64"))?;
        if first.len() != 74 {
            return Err(unreadable("the signature has the wrong length"));
        }
        match &first[..2] {
            algorithm if algorithm == PREHASHED => {}
            algorithm if algorithm == LEGACY => {
                return Err(unreadable("legacy (not prehashed) signatures aren't read"));
            }
            _ => return Err(unreadable("an unknown signature algorithm")),
        }
        Ok(Self {
            key_id: first[2..10].try_into().map_err(|_| unreadable("no key ID"))?,
            file_signature: first[10..].try_into().map_err(|_| unreadable("no signature"))?,
            comment,
            comment_signature: second
                .try_into()
                .map_err(|_| unreadable("the comment signature has the wrong length"))?,
        })
    }

    /// The trusted key that made it, once its comment signature holds and its comment is `expected`'s; checked
    /// before a byte of the file is fetched.
    ///
    /// # Errors
    /// [`SignatureError::NotSigned`] when no trusted key with its ID signed it, [`SignatureError::OtherStatement`]
    /// when it states another version, file or hash.
    pub fn accept(&self, keys: &[PublicKey], expected: &Statement) -> Result<PublicKey, SignatureError> {
        let mut signed = self.file_signature.to_vec();
        signed.extend_from_slice(self.comment.as_bytes());
        let comment_signature = Ed25519::from_bytes(&self.comment_signature);
        let key = keys
            .iter()
            .filter(|k| k.id() == self.key_id)
            .find(|k| k.0.verify_strict(&signed, &comment_signature).is_ok())
            .ok_or(SignatureError::NotSigned)?;
        let wanted = expected.comment();
        if self.comment != wanted {
            return Err(SignatureError::OtherStatement(format!(
                "it says \"{}\", the release \"{wanted}\"",
                self.comment
            )));
        }
        Ok(*key)
    }

    /// Whether the file's signature holds for the BLAKE2b-512 hash of the bytes received; checked after the download.
    ///
    /// # Errors
    /// [`SignatureError::OtherBytes`] when it doesn't.
    pub fn check_file(&self, key: &PublicKey, blake2b: &[u8; 64]) -> Result<(), SignatureError> {
        key.0
            .verify_strict(blake2b, &Ed25519::from_bytes(&self.file_signature))
            .map_err(|_| SignatureError::OtherBytes)
    }
}

/// The signature file for a file whose BLAKE2b-512 hash is `blake2b`, stating `statement`.
///
/// # Errors
/// [`SignatureError::MultilineComment`] when the statement has a line break.
pub fn sign(key: &SecretKey, blake2b: &[u8; 64], statement: &Statement) -> Result<String, SignatureError> {
    let comment = statement.comment();
    if comment.contains(['\n', '\r']) {
        return Err(SignatureError::MultilineComment);
    }
    let signer = key.signing_key();
    let file_signature = signer.sign(blake2b).to_bytes();
    let mut first = PREHASHED.to_vec();
    first.extend_from_slice(&key.public().id());
    first.extend_from_slice(&file_signature);
    let mut comment_message = file_signature.to_vec();
    comment_message.extend_from_slice(comment.as_bytes());
    let second = signer.sign(&comment_message).to_bytes();
    Ok(format!(
        "{UNTRUSTED}signature from timtapper-sign\n{}\n{TRUSTED}{comment}\n{}\n",
        STANDARD.encode(first),
        STANDARD.encode(second)
    ))
}

fn decode(text: &str) -> Option<Vec<u8>> {
    STANDARD.decode(text.trim()).ok()
}
