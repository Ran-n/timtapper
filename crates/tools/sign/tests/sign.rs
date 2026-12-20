/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 02:33:13.609066
+ Revised: 	2026/12/20 22:39:28.415926
*/

//! `timtapper-sign` end to end: a generated key signs a release file that the updater's check and an independent
//! minisign verifier both accept; keygen never overwrites; wrong inputs are refused with a reason; the README
//! publishes the built-in keys.

use std::path::Path;

use timtapper_sign::{run, sign_all, signature_path};
use timtapper_updater::signature::hashes;
use timtapper_updater::signature::minisign::{Signature, Statement};
use timtapper_updater::signature::{PublicKey, RELEASE_KEYS, SecretKey};
use timtapper_updater::target::VERSION;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn key_file(dir: &Path) -> (std::path::PathBuf, PublicKey) {
    let file = dir.join("signing.key");
    let printed = run(&args(&["keygen", file.to_str().expect("utf-8")])).expect("keygen");
    let hex = printed.lines().next().expect("the public key");
    (file, PublicKey::from_hex(hex).expect("a key"))
}

#[test]
fn a_generated_key_signs_what_both_verifiers_accept() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, public) = key_file(dir.path());
    let secret = SecretKey::from_hex(&std::fs::read_to_string(&file).expect("read")).expect("secret");
    let asset = dir.path().join(format!("timtapper-{VERSION}-x86_64.apk"));
    std::fs::write(&asset, b"apk bytes").expect("write");
    sign_all(&secret, &[asset.display().to_string()], VERSION).expect("signed");
    let text = std::fs::read_to_string(signature_path(&asset)).expect("minisig");

    let signature = Signature::parse(&text).expect("parsed");
    let digests = hashes::of(b"apk bytes");
    let statement = Statement {
        version: VERSION.into(),
        file: format!("timtapper-{VERSION}-x86_64.apk"),
        blake3: digests.blake3,
    };
    let signer = signature.accept(&[public], &statement).expect("the updater accepts it");
    signature.check_file(&signer, &digests.blake2b).expect("and the bytes");

    let minisign = minisign_verify::PublicKey::from_base64(&public.to_minisign()).expect("key");
    let decoded = minisign_verify::Signature::decode(&text).expect("signature");
    minisign
        .verify(b"apk bytes", &decoded, false)
        .expect("minisign accepts it");
}

#[test]
fn keygen_never_overwrites_a_key() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let before = std::fs::read(&file).expect("read");
    assert!(run(&args(&["keygen", file.to_str().expect("utf-8")])).is_err());
    assert_eq!(std::fs::read(&file).expect("read"), before);
}

#[cfg(unix)]
#[test]
fn a_new_key_is_readable_by_its_owner_alone() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let mode = std::fs::metadata(&file).expect("metadata").permissions().mode();
    assert_eq!(mode & 0o077, 0, "group or others may read the key: {mode:o}");
}

#[test]
fn a_file_of_another_release_is_refused_and_nothing_written() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let secret = SecretKey::from_hex(&std::fs::read_to_string(&file).expect("read")).expect("secret");
    let good = dir.path().join(format!("timtapper-{VERSION}-web.zip"));
    let other = dir.path().join("timtapper-0.0.1-web.zip");
    for path in [&good, &other] {
        std::fs::write(path, b"zip").expect("write");
    }
    let refused = sign_all(
        &secret,
        &[good.display().to_string(), other.display().to_string()],
        VERSION,
    );
    assert!(refused.expect_err("refused").0.contains("isn't a file of release"));
    assert!(
        !signature_path(&good).exists(),
        "nothing is written unless every file can be signed"
    );
}

#[test]
fn a_failed_signing_puts_back_the_signatures_it_replaced() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let secret = SecretKey::from_hex(&std::fs::read_to_string(&file).expect("read")).expect("secret");
    let first = dir.path().join(format!("timtapper-{VERSION}-x86_64.apk"));
    let second = dir.path().join(format!("timtapper-{VERSION}-web.zip"));
    for path in [&first, &second] {
        std::fs::write(path, b"bytes").expect("write");
    }
    std::fs::write(signature_path(&first), b"an earlier signature").expect("write");
    // a folder where the second signature goes: the first is replaced, then the run fails
    std::fs::create_dir(signature_path(&second)).expect("folder");
    let assets = [first.display().to_string(), second.display().to_string()];
    assert!(
        sign_all(&secret, &assets, VERSION).is_err(),
        "the second can't be written"
    );
    assert_eq!(
        std::fs::read(signature_path(&first)).expect("still there"),
        b"an earlier signature",
        "the earlier signature is put back, not removed"
    );
}

/// The names in `dir`, sorted: what a test can check the folder holds, leftovers included.
fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("read")
        .map(|entry| entry.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_file_already_named_like_the_temporary_one_is_left_alone() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let secret = SecretKey::from_hex(&std::fs::read_to_string(&file).expect("read")).expect("secret");
    let asset = dir.path().join(format!("timtapper-{VERSION}-web.zip"));
    std::fs::write(&asset, b"bytes").expect("write");
    // the person's own file under the name the temporary file used to take
    let mut old_temp = signature_path(&asset).into_os_string();
    old_temp.push(".part");
    std::fs::write(&old_temp, b"the person's notes").expect("written");
    sign_all(&secret, &[asset.display().to_string()], VERSION).expect("signed");
    assert_eq!(
        std::fs::read(&old_temp).expect("still there"),
        b"the person's notes",
        "a file of that name is never overwritten"
    );
    assert!(signature_path(&asset).is_file(), "the signature is written");
    assert_eq!(
        listing(dir.path()),
        {
            let mut expected = vec![
                asset.file_name().expect("name").to_string_lossy().into_owned(),
                signature_path(&asset)
                    .file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned(),
                Path::new(&old_temp)
                    .file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned(),
                file.file_name().expect("name").to_string_lossy().into_owned(),
            ];
            expected.sort();
            expected
        },
        "only the files and the person's own are there, no temporary file"
    );
}

/// Makes `path` read-only.
#[cfg(windows)]
fn lock(path: &Path) {
    let mut permissions = std::fs::metadata(path).expect("metadata").permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).expect("locked");
}

/// Makes `path` writable again, so the test's folder can be removed.
#[cfg(windows)]
fn unlock(path: &Path) {
    let mut permissions = std::fs::metadata(path).expect("metadata").permissions();
    let writable = false;
    permissions.set_readonly(writable);
    std::fs::set_permissions(path, permissions).expect("unlocked");
}

/// Windows: a read-only file where the second signature goes. Its bytes can be read (the snapshot passes) and a
/// temporary file beside it written, but the rename over it is refused, so the write fails at the rename.
#[test]
#[cfg(windows)]
fn a_signature_that_cannot_be_put_in_place_leaves_no_other_behind() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let secret = SecretKey::from_hex(&std::fs::read_to_string(&file).expect("read")).expect("secret");
    let first = dir.path().join(format!("timtapper-{VERSION}-x86_64.apk"));
    let second = dir.path().join(format!("timtapper-{VERSION}-web.zip"));
    for path in [&first, &second] {
        std::fs::write(path, b"bytes").expect("write");
    }
    let blocker = signature_path(&second);
    std::fs::write(&blocker, b"the second's old signature").expect("written");
    lock(&blocker);
    let before = listing(dir.path());
    let assets = [first.display().to_string(), second.display().to_string()];
    let refused = sign_all(&secret, &assets, VERSION);
    unlock(&blocker);
    let reason = refused.expect_err("the second signature can't be renamed into place");
    assert!(reason.0.contains(&blocker.display().to_string()), "{reason}");
    assert!(
        !signature_path(&first).exists(),
        "the first signature was written, and is removed again"
    );
    assert_eq!(
        std::fs::read(&blocker).expect("still there"),
        b"the second's old signature",
        "the blocked file is untouched"
    );
    assert_eq!(
        listing(dir.path()),
        before,
        "the temporary file was removed, nothing else left"
    );
}

#[test]
fn wrong_inputs_give_a_reason() {
    for bad in [
        &[][..],
        &["sign"][..],
        &["verify"][..],
        &["keys", "extra"][..],
        &["frobnicate"][..],
    ] {
        let refusal = run(&args(bad)).expect_err("refused");
        assert!(refusal.0.starts_with("usage:"), "{bad:?}: {refusal}");
    }
    let refusal = run(&args(&["public", "no-such-file"])).expect_err("refused");
    assert!(refusal.0.contains("no-such-file"), "{refusal}");
}

#[test]
fn the_readme_publishes_the_built_in_keys() {
    let readme =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../README.md")).expect("README.md");
    for hex in RELEASE_KEYS {
        let key = PublicKey::from_hex(hex).expect("a key").to_minisign();
        assert!(readme.contains(&key), "README.md lacks {key}");
    }
}

#[test]
fn a_piped_key_works_with_its_trailing_newline() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let dir = tempfile::tempdir().expect("dir");
    let (file, public) = key_file(dir.path());
    let secret = std::fs::read_to_string(&file).expect("read");
    let mut child = Command::new(env!("CARGO_BIN_EXE_timtapper-sign"))
        .args(["public", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("started");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(format!("{secret}\r\n").as_bytes())
        .expect("piped");
    let out = child.wait_with_output().expect("finished");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with(&public.to_hex()));
}

/// Runs the real program with `args`, trusting `key` instead of the built-in ones when given (a debug build's
/// `TIMTAPPER_UPDATE_KEY`); whether it succeeded, and what it printed.
fn program(args: &[&str], key: Option<&PublicKey>) -> (bool, String) {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_timtapper-sign"));
    command.args(args).env_remove("TIMTAPPER_UPDATE_KEY");
    if let Some(key) = key {
        command.env("TIMTAPPER_UPDATE_KEY", key.to_hex());
    }
    let out = command.output().expect("ran");
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.success(), text)
}

/// Two assets of this release, signed with a new key; their paths and the key.
fn signed_assets(dir: &Path) -> (Vec<String>, PublicKey) {
    let (file, public) = key_file(dir);
    let secret = SecretKey::from_hex(&std::fs::read_to_string(&file).expect("read")).expect("secret");
    let assets: Vec<String> = ["x86_64.apk", "web.zip"]
        .iter()
        .map(|end| {
            let asset = dir.join(format!("timtapper-{VERSION}-{end}"));
            std::fs::write(&asset, end.as_bytes()).expect("write");
            asset.display().to_string()
        })
        .collect();
    sign_all(&secret, &assets, VERSION).expect("signed");
    (assets, public)
}

#[test]
fn verify_names_every_good_file_and_the_key_it_holds_for() {
    let dir = tempfile::tempdir().expect("dir");
    let (assets, public) = signed_assets(dir.path());
    let hex = public.to_hex();
    let (ok, out) = program(&["verify", "--key", &hex, &assets[0], &assets[1]], None);
    assert!(ok, "{out}");
    for asset in &assets {
        assert!(
            out.contains(&format!("good: {asset} (key {})", public.to_minisign())),
            "{out}"
        );
    }
}

#[test]
fn verify_refuses_another_key_and_changed_bytes_naming_each_file() {
    let dir = tempfile::tempdir().expect("dir");
    let (assets, _) = signed_assets(dir.path());
    // the built-in keys never signed these
    let (ok, out) = program(&["verify", &assets[0]], None);
    assert!(!ok && out.contains(&assets[0]), "{out}");
    std::fs::create_dir(dir.path().join("other")).expect("dir");
    let (_, public) = key_file(&dir.path().join("other"));
    std::fs::write(&assets[1], b"changed").expect("tamper");
    let hex = public.to_hex();
    let (ok, out) = program(&["verify", "--key", &hex, &assets[0], &assets[1]], None);
    assert!(!ok && out.contains(&assets[0]) && out.contains(&assets[1]), "{out}");
    std::fs::remove_file(signature_path(Path::new(&assets[0]))).expect("unsigned");
    let (ok, out) = program(&["verify", "--key", &hex, &assets[0]], None);
    assert!(!ok && out.contains(".minisig"), "{out}");
}

#[test]
fn verify_trusts_only_the_built_in_keys_unless_told_another() {
    let dir = tempfile::tempdir().expect("dir");
    let (assets, public) = signed_assets(dir.path());
    // a debug build's TIMTAPPER_UPDATE_KEY is not a key to verify with
    let (ok, out) = program(&["verify", &assets[0]], Some(&public));
    assert!(!ok && out.contains(&assets[0]), "{out}");
    let (ok, out) = program(&["verify", "--key", "not hex", &assets[0]], None);
    assert!(!ok && out.contains("--key"), "{out}");
    let (ok, _) = program(&["verify", "--key"], None);
    assert!(!ok, "a flag with no key is refused");
}

#[cfg(windows)]
#[test]
fn a_new_key_is_readable_by_its_owner_alone() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let acl = timtapper_sign::acl::dacl_text(&file).expect("read the access list");
    let user = timtapper_sign::acl::user_sid_text().expect("the user's SID");
    // protected (no inherited entries), and exactly one allow entry: full access for the current user, by its SID
    assert_eq!(acl, format!("D:P(A;;FA;;;{})", sddl_name(&user)));
}

/// How SDDL writes an account: the built-in Administrator (RID 500, a CI runner's user) and Guest (501) by their
/// aliases, every other account by its SID.
#[cfg(windows)]
fn sddl_name(sid: &str) -> &str {
    if sid.ends_with("-500") {
        "LA"
    } else if sid.ends_with("-501") {
        "LG"
    } else {
        sid
    }
}

#[cfg(windows)]
#[test]
fn the_built_in_accounts_are_written_by_their_aliases() {
    assert_eq!(sddl_name("S-1-5-21-1-2-3-500"), "LA");
    assert_eq!(sddl_name("S-1-5-21-1-2-3-501"), "LG");
    assert_eq!(sddl_name("S-1-5-21-1-2-3-1001"), "S-1-5-21-1-2-3-1001");
}

#[cfg(windows)]
#[test]
fn the_key_file_is_owned_by_the_current_user_from_its_creation() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let user = timtapper_sign::acl::user_sid_text().expect("the user's SID");
    let owner = timtapper_sign::acl::owner_text(&file).expect("the owner");
    assert_eq!(owner, user);
}

#[test]
fn keys_lists_the_built_in_keys_in_minisign_form() {
    let (ok, out) = program(&["keys"], None);
    assert!(ok, "{out}");
    let expected: Vec<String> = RELEASE_KEYS
        .iter()
        .map(|hex| PublicKey::from_hex(hex).expect("a key").to_minisign())
        .collect();
    assert_eq!(out.lines().collect::<Vec<_>>(), expected);
}

#[test]
fn the_sign_command_signs_each_file_named_and_wants_at_least_one() {
    let dir = tempfile::tempdir().expect("dir");
    let (file, _) = key_file(dir.path());
    let key = file.display().to_string();
    let refusal = run(&args(&["sign", &key])).expect_err("no file to sign");
    assert!(refusal.0.starts_with("usage:"), "{refusal}");
    let asset = dir.path().join(format!("timtapper-{VERSION}-x86_64.apk"));
    std::fs::write(&asset, b"apk bytes").expect("write");
    run(&args(&["sign", &key, &asset.display().to_string()])).expect("signed");
    assert!(signature_path(&asset).is_file());
}
