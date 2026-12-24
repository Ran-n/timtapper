#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 02:38:16.034976
Revised: 2026/12/24 18:20:38.369007

What every release file gets beside it: a BLAKE3 checksum (`<file>.b3`, b3sum's format, so `b3sum --check` reads it)
and a signature in minisign's format (`<file>.minisig`, by `timtapper-sign`). The signing key is decrypted from
~/.release-keys/timtapper-release-signing.key.gpg (the user's GPG key, no prompt) straight into `timtapper-sign sign -`;
until that encrypted file is made (TODO.md, "Key custody") the plain key beside it is piped in instead (the development
docs, "Releases").
"""

import logging
import subprocess
from pathlib import Path

import blake3

ROOT = Path(__file__).resolve().parents[1]
SIGNING_KEY = Path.home() / ".release-keys" / "timtapper-release-signing.key.gpg"
# the plain key, used only until the encrypted one exists (TODO.md, "Key custody")
PLAIN_SIGNING_KEY = SIGNING_KEY.with_suffix("")
_log = logging.getLogger("packaging.release_files")


def write_checksum(path: Path) -> Path:
    """`<path>.b3` in b3sum's format."""
    checksum = path.with_name(path.name + ".b3")
    digest = blake3.blake3(path.read_bytes()).hexdigest()
    checksum.write_text(f"{digest}  {path.name}\n", encoding="utf-8", newline="\n")
    return checksum


TOOL = ["cargo", "run", "-q", "--release", "-p", "timtapper-sign", "--"]


def sign(paths: list[Path], key: Path = SIGNING_KEY) -> None:
    """`<file>.minisig` beside each of `paths`, then each checked against the keys built into the app. The key is
    decrypted only into the pipe; the plain key is used only while the encrypted one isn't made yet."""
    if key == SIGNING_KEY and not key.is_file() and PLAIN_SIGNING_KEY.is_file():
        _log.warning("signing with the plain key %s: the encrypted one isn't made yet", PLAIN_SIGNING_KEY)
        signed = subprocess.run(
            [*TOOL, "sign", "-", *map(str, paths)], input=PLAIN_SIGNING_KEY.read_bytes(), cwd=ROOT, check=False
        )
    else:
        signed = sign_encrypted(paths, key)
    if signed.returncode != 0:
        raise SystemExit("timtapper-sign refused to sign")
    subprocess.run([*TOOL, "verify", *map(str, paths)], cwd=ROOT, check=True)
    _log.info("signed %d files", len(paths))


def sign_encrypted(paths: list[Path], key: Path) -> subprocess.CompletedProcess[bytes]:
    """Signs `paths` with the GPG-encrypted `key`, decrypted into the signing tool's input only."""
    if not key.is_file():
        raise SystemExit(f"{key} is missing: the release signing key (see the development docs, 'Releases')")
    decrypt = ["gpg", "--batch", "-q", "--pinentry-mode", "error", "-d", str(key)]
    with subprocess.Popen(decrypt, stdout=subprocess.PIPE) as gpg:
        signed = subprocess.run([*TOOL, "sign", "-", *map(str, paths)], stdin=gpg.stdout, cwd=ROOT, check=False)
        gpg.stdout.close()
    if gpg.returncode != 0:
        raise SystemExit("gpg couldn't decrypt the signing key without a prompt: stop and fix the GPG key")
    return signed


def finish(paths: list[Path], signed: bool) -> None:
    """Checksums for every file, and signatures unless `signed` is off (a local test build). A signature left by an
    earlier build of the same name goes first: it isn't the new file's."""
    for path in paths:
        write_checksum(path)
        path.with_name(path.name + ".minisig").unlink(missing_ok=True)
    if signed:
        sign(paths)
