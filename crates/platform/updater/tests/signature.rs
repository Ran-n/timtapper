/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:59.789686
+ Revised: 	2026/12/08 16:27:35.805279
*/

//! The release signature: minisign's format checked by an independent implementation (`minisign-verify`), and
//! every way a signature must be refused.

use proptest::prelude::*;
use timtapper_updater::signature::hashes;
use timtapper_updater::signature::minisign::{Signature, SignatureError, Statement, sign};
use timtapper_updater::signature::{PublicKey, SecretKey, to_hex};

const FILE: &[u8] = b"the bytes of timtapper-1.6.0-x86_64.apk";

fn key(seed: u8) -> SecretKey {
    SecretKey::from_hex(&to_hex(&[seed; 32])).expect("a key")
}

fn statement(bytes: &[u8]) -> Statement {
    Statement {
        version: "1.6.0".into(),
        file: "timtapper-1.6.0-x86_64.apk".into(),
        blake3: hashes::of(bytes).blake3,
    }
}

fn signed(secret: &SecretKey, bytes: &[u8]) -> String {
    sign(secret, &hashes::of(bytes).blake2b, &statement(bytes)).expect("signed")
}

fn verified(text: &str, keys: &[PublicKey], bytes: &[u8]) -> Result<PublicKey, SignatureError> {
    let signature = Signature::parse(text)?;
    let key = signature.accept(keys, &statement(bytes))?;
    signature.check_file(&key, &hashes::of(bytes).blake2b)?;
    Ok(key)
}

#[test]
fn an_independent_minisign_verifier_accepts_what_is_signed() {
    let secret = key(7);
    let text = signed(&secret, FILE);
    let public = minisign_verify::PublicKey::from_base64(&secret.public().to_minisign()).expect("minisign's key");
    let signature = minisign_verify::Signature::decode(&text).expect("minisign's signature");
    public.verify(FILE, &signature, false).expect("minisign accepts it");
    assert_eq!(signature.trusted_comment(), statement(FILE).comment());
    assert!(public.verify(b"other bytes", &signature, false).is_err());
}

#[test]
fn a_genuine_signature_is_accepted_by_its_own_key() {
    let secret = key(1);
    let text = signed(&secret, FILE);
    assert_eq!(verified(&text, &[secret.public()], FILE), Ok(secret.public()));
}

#[test]
fn either_trusted_key_is_enough() {
    let (signing, backup) = (key(1), key(2));
    let keys = [signing.public(), backup.public()];
    assert!(verified(&signed(&signing, FILE), &keys, FILE).is_ok());
    assert!(verified(&signed(&backup, FILE), &keys, FILE).is_ok());
    // a key rotated out no longer counts
    assert_eq!(
        verified(&signed(&signing, FILE), &[backup.public()], FILE),
        Err(SignatureError::NotSigned)
    );
}

#[test]
fn a_strangers_signature_is_not_signed() {
    let text = signed(&key(9), FILE);
    assert_eq!(
        verified(&text, &[key(1).public()], FILE),
        Err(SignatureError::NotSigned)
    );
}

#[test]
fn another_version_file_or_hash_is_refused_before_the_download() {
    let secret = key(1);
    let signature = Signature::parse(&signed(&secret, FILE)).expect("parsed");
    let mut others = vec![statement(FILE); 3];
    others[0].version = "1.5.9".into();
    others[1].file = "timtapper-1.6.0-arm64-v8a.apk".into();
    others[2].blake3 = hashes::of(b"other").blake3;
    for other in others {
        assert!(matches!(
            signature.accept(&[secret.public()], &other),
            Err(SignatureError::OtherStatement(_))
        ));
    }
}

#[test]
fn the_hash_case_doesnt_matter() {
    let secret = key(1);
    let signature = Signature::parse(&signed(&secret, FILE)).expect("parsed");
    let mut upper = statement(FILE);
    upper.blake3 = upper.blake3.to_ascii_uppercase();
    assert!(signature.accept(&[secret.public()], &upper).is_ok());
}

#[test]
fn other_bytes_are_refused_after_the_download() {
    let secret = key(1);
    let text = signed(&secret, FILE);
    let signature = Signature::parse(&text).expect("parsed");
    let key = signature
        .accept(&[secret.public()], &statement(FILE))
        .expect("accepted");
    assert_eq!(
        signature.check_file(&key, &hashes::of(b"tampered").blake2b),
        Err(SignatureError::OtherBytes)
    );
}

#[test]
fn line_breaks_and_the_untrusted_comment_change_nothing() {
    let secret = key(1);
    let text = signed(&secret, FILE);
    let crlf = text.replace('\n', "\r\n");
    let renamed = text.replacen("signature from timtapper-sign", "anything at all", 1);
    for variant in [crlf, renamed] {
        assert!(verified(&variant, &[secret.public()], FILE).is_ok(), "{variant}");
    }
}

#[test]
fn parts_of_two_genuine_signatures_cant_be_mixed() {
    let secret = key(1);
    let first: Vec<String> = signed(&secret, FILE).lines().map(str::to_owned).collect();
    let other: Vec<String> = signed(&secret, b"other").lines().map(str::to_owned).collect();
    let mixed = format!("{}\n{}\n{}\n{}\n", first[0], other[1], first[2], first[3]);
    assert_eq!(
        verified(&mixed, &[secret.public()], FILE),
        Err(SignatureError::NotSigned)
    );
}

#[test]
fn a_changed_key_id_is_refused() {
    let secret = key(1);
    let text = signed(&secret, FILE);
    let mut signature = Signature::parse(&text).expect("parsed");
    signature.key_id[0] ^= 1;
    assert_eq!(
        signature.accept(&[secret.public()], &statement(FILE)),
        Err(SignatureError::NotSigned)
    );
}

/// `text` with its signature's algorithm bytes replaced by `bytes`.
fn with_algorithm(text: &str, bytes: [u8; 2]) -> String {
    use base64::Engine;
    let lines: Vec<&str> = text.lines().collect();
    let engine = base64::engine::general_purpose::STANDARD;
    let mut first = engine.decode(lines[1]).expect("base64");
    first[..2].copy_from_slice(&bytes);
    format!("{}\n{}\n{}\n{}\n", lines[0], engine.encode(first), lines[2], lines[3])
}

#[test]
fn malformed_signatures_are_named_unreadable() {
    let text = signed(&key(1), FILE);
    let lines: Vec<&str> = text.lines().collect();
    let cases = [
        (String::new(), "no untrusted comment line"),
        (lines[..2].join("\n"), "no trusted comment line"),
        (lines[..3].join("\n"), "no comment signature line"),
        (text.replacen("untrusted comment: ", "", 1), "no untrusted comment"),
        (
            text.replacen(
                "
trusted comment: ",
                "
comment: ",
                1,
            ),
            "no trusted comment",
        ),
        (text.replacen(lines[1], "!!!", 1), "the signature isn't base64"),
        (text.replacen(lines[1], "RUQ=", 1), "the signature has the wrong length"),
        (
            text.replacen(lines[3], "AAAA", 1),
            "the comment signature has the wrong length",
        ),
        (
            with_algorithm(&text, *b"Ed"),
            "legacy (not prehashed) signatures aren't read",
        ),
        (with_algorithm(&text, *b"Xx"), "an unknown signature algorithm"),
    ];
    for (bad, why) in cases {
        assert_eq!(
            Signature::parse(&bad),
            Err(SignatureError::Unreadable(why.into())),
            "{bad}"
        );
    }
}

#[test]
fn a_multiline_statement_is_never_signed() {
    let mut statement = statement(FILE);
    statement.file = "a\nb".into();
    assert_eq!(
        sign(&key(1), &hashes::of(FILE).blake2b, &statement),
        Err(SignatureError::MultilineComment)
    );
}

proptest! {
    #[test]
    fn changing_any_character_of_a_signature_refuses_it(at in 0usize..400, with in b'0'..=b'z') {
        let secret = key(1);
        let text = signed(&secret, FILE);
        let lines: Vec<&str> = text.lines().collect();
        // the untrusted comment is not signed; every other character is
        let start = lines[0].len() + 1;
        let at = start + at % (text.len() - start - 1);
        prop_assume!(text.as_bytes()[at] != with && text.as_bytes()[at] != b'\n');
        let mut changed = text.into_bytes();
        changed[at] = with;
        let changed = String::from_utf8(changed).expect("ascii");
        prop_assert!(verified(&changed, &[secret.public()], FILE).is_err(), "{changed}");
    }
}
