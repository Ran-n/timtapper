/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:59.911962
+ Revised: 	2026/12/08 16:26:57.154236
*/

//! Release keys and the two hashes: the built-in keys, key forms and parsing, reference vectors, `.b3` files.

use timtapper_updater::signature::hashes::{self, b3_line, parse_b3};
use timtapper_updater::signature::{KeyError, PublicKey, RELEASE_KEYS, SecretKey, from_hex, to_hex};

const FILE: &[u8] = b"the bytes of timtapper-1.6.0-x86_64.apk";

fn key(seed: u8) -> SecretKey {
    SecretKey::from_hex(&to_hex(&[seed; 32])).expect("a key")
}

#[test]
fn the_built_in_keys_are_valid_and_distinct() {
    let keys: Vec<PublicKey> = RELEASE_KEYS
        .iter()
        .map(|k| PublicKey::from_hex(k).expect("a valid key"))
        .collect();
    assert_ne!(keys[0], keys[1], "the backup is another key");
    assert_ne!(keys[0].id(), keys[1].id());
}

#[test]
fn malformed_keys_are_named() {
    assert_eq!(PublicKey::from_hex(""), Err(KeyError::NotHex));
    assert_eq!(PublicKey::from_hex("zz"), Err(KeyError::NotHex));
    assert_eq!(PublicKey::from_hex(&"ab".repeat(31)), Err(KeyError::NotHex));
    assert!(
        SecretKey::from_hex(&format!("  {}\r\n", "0f".repeat(32))).is_ok(),
        "whitespace trimmed"
    );
    assert_eq!(from_hex("abc"), None, "an odd length");
    assert_eq!(from_hex("éé"), None, "not ASCII");
    assert_eq!(from_hex("0aFf"), Some(vec![0x0a, 0xff]));
}

#[test]
fn a_secret_key_is_stored_as_the_hex_it_was_read_from() {
    let hex = to_hex(&[0x5a; 32]);
    assert_eq!(hex.len(), 64);
    let secret = SecretKey::from_hex(&hex).expect("a key");
    assert_eq!(secret.to_hex(), hex);
}

#[test]
fn a_public_key_in_minisigns_form_starts_rw() {
    let public = key(3).public().to_minisign();
    assert_eq!(public.len(), 56);
    assert!(public.starts_with("RW"), "{public}");
}

#[test]
fn reference_vectors_pin_both_hashes() {
    let empty = hashes::of(b"");
    assert_eq!(
        empty.blake3,
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
    assert_eq!(
        to_hex(&empty.blake2b),
        "786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419\
         d25e1031afee585313896444934eb04b903a685b1448b755d56f701afe9be2ce"
    );
}

#[test]
fn a_b3_file_gives_its_hash_lowercase() {
    let hash = hashes::of(FILE).blake3;
    assert_eq!(parse_b3(&b3_line(&hash.to_ascii_uppercase(), "x")), Ok(hash));
    assert!(parse_b3("short").is_err());
    assert!(parse_b3(&"g".repeat(64)).is_err());
    assert_eq!(from_hex("0aFF"), Some(vec![0x0a, 0xff]));
}
