/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:08.887380
+ Revised: 	2026/12/15 11:36:58.775010
*/

//! `timtapper-sign`: makes the release keys and signs every release file, in minisign's format, with the code the
//! updater checks them with (`timtapper_updater::signature`).
//!
//! ```text
//! timtapper-sign keygen <secret-file>        a new key (never overwrites); prints its public key
//! timtapper-sign public <secret-file>        the public key again, hex then minisign's form
//! timtapper-sign sign <secret-file> <file>…  writes <file>.minisig beside each file
//! timtapper-sign verify [--key <public-hex>] <file>…   checks each <file>.minisig against the built-in keys (or
//!                                            the one key named)
//! timtapper-sign keys                        the built-in keys in minisign's form, signing key first
//! ```
//!
//! `<secret-file>` may be `-`: the key is then read from standard input (pasted at a hidden prompt in a terminal,
//! else piped, e.g. from `gpg -d`), so it never rests in a plain file. Files are signed as the workspace's version,
//! and one whose name isn't `timtapper-<that version>-…` (or `timtapper-<version>.aab`) is refused: sign from the
//! tag's checkout.

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};

#[cfg(windows)]
pub mod acl;

use timtapper_updater::signature::hashes;
use timtapper_updater::signature::minisign::{Signature, Statement, sign};
use timtapper_updater::signature::{PublicKey, SecretKey, built_in_keys};
use timtapper_updater::target::VERSION;

/// A command that couldn't be done, as a sentence for the terminal.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Refusal(pub String);

fn refuse(text: impl Into<String>) -> Refusal {
    Refusal(text.into())
}

/// Runs the command in `args` (without the program name); returns what to print.
///
/// # Errors
/// [`Refusal`] saying why the command couldn't be done.
pub fn run(args: &[String]) -> Result<String, Refusal> {
    let rest = args.get(1..).unwrap_or_default();
    match (args.first().map(String::as_str), rest) {
        (Some("keygen"), [file]) => keygen(Path::new(file)),
        (Some("public"), [file]) => Ok(public_lines(&read_secret(file)?.public())),
        (Some("sign"), [file, assets @ ..]) if !assets.is_empty() => sign_all(&read_secret(file)?, assets, VERSION),
        (Some("verify"), rest) => verify_command(rest),
        (Some("keys"), []) => keys(),
        _ => Err(refuse(USAGE)),
    }
}

/// The usage text.
pub const USAGE: &str = "usage: timtapper-sign keygen <secret-file> | public <secret-file> | \
sign <secret-file> <file>... | verify <file>... | keys   (<secret-file> may be - for standard input)";

fn keygen(file: &Path) -> Result<String, Refusal> {
    let key = SecretKey::generate().map_err(|e| refuse(format!("no random key: {e}")))?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true); // never overwrites a key
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600); // the owner's alone, from its first byte
    let mut out = options
        .open(file)
        .map_err(|e| refuse(format!("{}: {e}", file.display())))?;
    restrict_new_key(file)?;
    std::io::Write::write_all(&mut out, format!("{}\n", key.to_hex()).as_bytes())
        .map_err(|e| refuse(format!("{}: {e}", file.display())))?;
    Ok(public_lines(&key.public()))
}

/// Windows: the new, still empty key file gets the owner-only access list before the key is written; if that fails
/// the file is removed, so no key is left readable by others.
#[cfg(windows)]
fn restrict_new_key(file: &Path) -> Result<(), Refusal> {
    let Err(why) = acl::set_owner_only(file) else {
        return Ok(());
    };
    match std::fs::remove_file(file) {
        Ok(()) => Err(refuse(why)),
        Err(err) => Err(refuse(format!(
            "{why}; and the unrestricted key file wasn't removed: {err}"
        ))),
    }
}

/// Unix: the mode was set when the file was created.
#[cfg(not(windows))]
#[expect(clippy::unnecessary_wraps, reason = "one signature on every platform")]
fn restrict_new_key(_: &Path) -> Result<(), Refusal> {
    Ok(())
}

fn public_lines(key: &PublicKey) -> String {
    format!("{}\n{}", key.to_hex(), key.to_minisign())
}

fn read_secret(file: &str) -> Result<SecretKey, Refusal> {
    let text = if file == "-" {
        read_stdin_secret()?
    } else {
        std::fs::read_to_string(file).map_err(|e| refuse(format!("{file}: {e}")))?
    };
    SecretKey::from_hex(&text).map_err(|e| refuse(format!("the secret key: {e}")))
}

fn read_stdin_secret() -> Result<String, Refusal> {
    if std::io::stdin().is_terminal() {
        return rpassword::prompt_password("Secret key: ").map_err(|e| refuse(format!("no key read: {e}")));
    }
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| refuse(format!("no key read: {e}")))?;
    Ok(text)
}

/// The signature file's path for `asset`.
#[must_use]
pub fn signature_path(asset: &Path) -> PathBuf {
    let mut name = asset.as_os_str().to_owned();
    name.push(".minisig");
    PathBuf::from(name)
}

fn statement(asset: &Path, version: &str) -> Result<(Statement, [u8; 64]), Refusal> {
    let name = asset
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| refuse(format!("{}: no file name", asset.display())))?;
    if !name.starts_with(&format!("timtapper-{version}-")) && name != format!("timtapper-{version}.aab") {
        return Err(refuse(format!(
            "{name} isn't a file of release {version}: sign from the tag's checkout"
        )));
    }
    let bytes = std::fs::read(asset).map_err(|e| refuse(format!("{}: {e}", asset.display())))?;
    let digests = hashes::of(&bytes);
    let statement = Statement {
        version: version.into(),
        file: name.into(),
        blake3: digests.blake3,
    };
    Ok((statement, digests.blake2b))
}

/// Signs every asset as release `version`; writes nothing unless every one can be signed.
///
/// # Errors
/// [`Refusal`] naming the first file that can't be signed or written.
pub fn sign_all(key: &SecretKey, assets: &[String], version: &str) -> Result<String, Refusal> {
    let mut signed = Vec::new();
    for asset in assets {
        let path = Path::new(asset);
        let (statement, blake2b) = statement(path, version)?;
        let text = sign(key, &blake2b, &statement).map_err(|e| refuse(e.to_string()))?;
        signed.push((signature_path(path), text));
    }
    for (path, text) in &signed {
        std::fs::write(path, text).map_err(|e| refuse(format!("{}: {e}", path.display())))?;
    }
    Ok(signed
        .iter()
        .map(|(path, _)| format!("signed {}", path.display()))
        .collect::<Vec<_>>()
        .join("\n"))
}

/// Checks every asset's signature against `keys` as release `version`.
///
/// # Errors
/// [`Refusal`] naming every file whose signature doesn't hold.
pub fn verify_all(keys: &[PublicKey], assets: &[String], version: &str) -> Result<String, Refusal> {
    let (good, bad): (Vec<_>, Vec<_>) = assets
        .iter()
        .map(|asset| verify_one(Path::new(asset), version, keys).map_err(|e| format!("{asset}: {e}")))
        .partition(Result::is_ok);
    if bad.is_empty() {
        Ok(good.into_iter().flatten().collect::<Vec<_>>().join("\n"))
    } else {
        Err(refuse(
            bad.into_iter().filter_map(Result::err).collect::<Vec<_>>().join("\n"),
        ))
    }
}

/// `verify`'s arguments: the built-in keys, or the one `--key <public-hex>` names (never a debug build's override).
fn verify_command(rest: &[String]) -> Result<String, Refusal> {
    let (keys, assets) = match rest {
        [flag, key, assets @ ..] if flag == "--key" => {
            let key = PublicKey::from_hex(key).map_err(|e| refuse(format!("--key: {e}")))?;
            (vec![key], assets)
        }
        _ => (
            built_in_keys().map_err(|e| refuse(format!("a built-in key: {e}")))?,
            rest,
        ),
    };
    if assets.is_empty() {
        return Err(refuse(USAGE));
    }
    verify_all(&keys, assets, VERSION)
}

fn verify_one(asset: &Path, version: &str, keys: &[PublicKey]) -> Result<String, Refusal> {
    let (statement, blake2b) = statement(asset, version)?;
    let path = signature_path(asset);
    let text = std::fs::read_to_string(&path).map_err(|e| refuse(format!("{}: {e}", path.display())))?;
    let signature = Signature::parse(&text).map_err(|e| refuse(e.to_string()))?;
    let key = signature.accept(keys, &statement).map_err(|e| refuse(e.to_string()))?;
    signature
        .check_file(&key, &blake2b)
        .map_err(|e| refuse(e.to_string()))?;
    Ok(format!("good: {} (key {})", asset.display(), key.to_minisign()))
}

fn keys() -> Result<String, Refusal> {
    let keys = built_in_keys().map_err(|e| refuse(format!("a built-in key: {e}")))?;
    Ok(keys.iter().map(PublicKey::to_minisign).collect::<Vec<_>>().join("\n"))
}
