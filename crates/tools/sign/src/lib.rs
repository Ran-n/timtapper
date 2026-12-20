/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:08.887380
+ Revised: 	2026/12/20 00:05:05.110931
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
    let out = create_new_key(file)?;
    store_key(file, out, &format!("{}\n", key.to_hex()))?;
    Ok(public_lines(&key.public()))
}

/// The new key file, created empty and readable by its owner alone, never over an existing file. Unix: mode 0600
/// from the first byte. Windows: the owner-only access list from creation ([`acl::create_owner_only`]).
#[cfg(unix)]
fn create_new_key(file: &Path) -> Result<std::fs::File, Refusal> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(file)
        .map_err(|e| refuse(format!("{}: {e}", file.display())))
}

/// See the Unix version.
#[cfg(windows)]
fn create_new_key(file: &Path) -> Result<std::fs::File, Refusal> {
    acl::create_owner_only(file).map_err(|why| refuse(format!("{}: {why}", file.display())))
}

/// Writes `text` into the new key file through `out` and closes it. A write that fails leaves no key behind: the
/// file is removed (a removal that fails too is reported with it).
fn store_key(file: &Path, mut out: impl std::io::Write, text: &str) -> Result<(), Refusal> {
    let written = out.write_all(text.as_bytes()).and_then(|()| out.flush());
    drop(out); // Windows can't remove a file that is still open
    let Err(err) = written else {
        return Ok(());
    };
    match std::fs::remove_file(file) {
        Ok(()) => Err(refuse(format!(
            "{}: {err}; the partial key was removed",
            file.display()
        ))),
        Err(gone) => Err(refuse(format!(
            "{}: {err}; and the partial key wasn't removed: {gone}",
            file.display()
        ))),
    }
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

/// Signs every asset as release `version`: all in memory first, so nothing is written unless every one can be signed;
/// a write that then fails removes the signatures already written (see `write_all`).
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
    write_all(&signed)?;
    Ok(signed
        .iter()
        .map(|(path, _)| format!("signed {}", path.display()))
        .collect::<Vec<_>>()
        .join("\n"))
}

/// Puts each signature file in place: each is written to a temporary name beside its file and renamed over the
/// file's name, so a file is never half written. A failure puts back the bytes each file had before this run (or
/// removes the file when it had none), so a release never ends up with fewer signatures than it started with; one that
/// couldn't be put back is named in the refusal.
fn write_all(signed: &[(PathBuf, String)]) -> Result<(), Refusal> {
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

/// Writes `bytes` to `path` through a temporary file beside it, renamed into place. A failure removes the temporary
/// file; one that can't be removed is named in the message.
fn write_one(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".part");
    let temp = PathBuf::from(temp);
    let result = std::fs::write(&temp, bytes).and_then(|()| std::fs::rename(&temp, path));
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

#[cfg(test)]
mod tests {
    use std::io::{self, Write};

    use super::store_key;

    /// A writer whose every write fails, as a full disk does.
    struct Full;

    impl Write for Full {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("the disk is full"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_key_that_cannot_be_written_leaves_no_file_behind() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("key.secret");
        std::fs::write(&file, b"").expect("the new file");
        let err = store_key(&file, Full, "key\n").expect_err("the write fails");
        assert!(err.0.contains("the disk is full"), "{}", err.0);
        assert!(err.0.contains("the partial key was removed"), "{}", err.0);
        assert!(!file.exists(), "no key is left behind");
    }

    #[test]
    fn a_key_that_is_written_is_kept() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("key.secret");
        let out = std::fs::File::create(&file).expect("the new file");
        store_key(&file, out, "key\n").expect("written");
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "key\n");
    }
}
