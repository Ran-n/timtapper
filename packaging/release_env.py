#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:26:24.464277
Revised: 2026/12/23 22:29:55.298873

Keeps build-machine paths out of release artifacts.

A Rust binary carries the source path of every panic location: the workspace's and the cargo registry's, both under
the builder's home folder, so a release would name the user who built it. `release_env()` returns the build
environment with `RUSTFLAGS` remapping those folders to neutral ones (`/timtapper`, `/cargo`, `/rustup`, `/home`);
`scan()` then looks inside a finished artifact (a file, or a zip, APK or AAB with every nested zip unpacked in memory)
for anything still naming the home folder or the user, and the build fails on any finding before it signs.

Remapping isn't enough: Dioxus's `asset!` keeps each asset's absolute source path in the binary as plain data, which
dx reads to bundle the file (it canonicalizes it, so building through a `subst` drive or a junction doesn't help).
Once dx has bundled, a release build's binary never reads it again (a bundled app finds its assets by their bundled
path), so `scrub()` overwrites the workspace's path in the built binary with a neutral one of the same length, and
the home folder's too, which C dependencies keep in their assertion messages.

Usage: python packaging/release_env.py scan <artifact>...   (exit 1 naming every finding)
"""

import io
import logging
import os
import re
import sys
import zipfile
from collections.abc import Iterator, Mapping
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
_log = logging.getLogger("packaging.release_env")


@dataclass(frozen=True)
class Remap:
    """One `--remap-path-prefix`: a folder on this machine and what artifacts call it instead."""

    folder: Path
    neutral: str

    def flag(self) -> str:
        if " " in str(self.folder):
            # RUSTFLAGS splits on spaces: such a folder can't be passed whole
            raise SystemExit(f"{self.folder} holds a space: build from a folder without one")
        return f"--remap-path-prefix={self.folder}={self.neutral}"


def remaps(env: Mapping[str, str], home: Path, workspace: Path = ROOT) -> list[Remap]:
    """The folders to remap, the most general first: rustc applies the last matching remap, so a specific folder
    under the home folder (the cargo registry, the workspace) keeps its own name rather than `/home/...`."""
    cargo = Path(env.get("CARGO_HOME") or home / ".cargo")
    rustup = Path(env.get("RUSTUP_HOME") or home / ".rustup")
    return [
        Remap(home, "/home"),
        Remap(rustup, "/rustup"),
        Remap(cargo, "/cargo"),
        Remap(workspace, "/timtapper"),
    ]


def release_env(env: Mapping[str, str] | None = None, home: Path | None = None) -> dict[str, str]:
    """The build environment for a release: `env` (default this process's) with the remaps appended to `RUSTFLAGS`."""
    env = dict(os.environ if env is None else env)
    flags = [r.flag() for r in remaps(env, home or Path.home())]
    env["RUSTFLAGS"] = " ".join([*env.get("RUSTFLAGS", "").split(), *flags])
    return env


def neutral_path(length: int, name: str = "/timtapper") -> bytes:
    """A path of `length` bytes that names nobody: `name`, padded with slashes in front."""
    if length < len(name):
        raise SystemExit(f"a path of {length} characters is too short to overwrite with {name}")
    return name.rjust(length, "/").encode()


def slash_forms(folder: Path) -> set[str]:
    """`folder` with forward slashes and with backslashes, whatever system this runs on: a Windows build stores
    either, and a test on Linux checks Windows paths too."""
    posix = str(folder).replace("\\", "/")
    return {posix, posix.replace("/", "\\")}


def scrub(path: Path, workspace: Path = ROOT, home: Path | None = None) -> int:
    """Overwrites the workspace's and then the home folder's path in the built binary `path` (either slash style, any
    letter case, UTF-8 or UTF-16) with a neutral path of the same length (`////timtapper`, `/////home`), so the binary
    keeps its layout; returns how many were overwritten. The workspace's are Dioxus's asset source paths; the home
    folder's are C libraries' `__FILE__` in assertion messages (aws-lc, through the cargo registry), which no Rust
    remap reaches."""
    data = path.read_bytes()
    count = 0
    for folder, name in ((workspace, "/timtapper"), (home or Path.home(), "/home")):
        for form in slash_forms(folder):
            # UTF-8, and UTF-16 as MSVC keeps wide strings (`__FILEW__`)
            for encoding in ("utf-8", "utf-16-le"):
                data, found = _overwrite(data, form, name, encoding=encoding)
                count += found
    path.write_bytes(data)
    _log.info("%s: %d build-machine paths overwritten", path.name, count)
    return count


def _overwrite(data: bytes, form: str, name: str, *, encoding: str) -> tuple[bytes, int]:
    """`data` with every `form` (any letter case, in `encoding`) replaced by `name` padded to the same length."""
    width = len("a".encode(encoding))

    def neutral(match: re.Match[bytes]) -> bytes:
        return neutral_path(len(match.group()) // width, name).decode().encode(encoding)

    return re.compile(re.escape(form.encode(encoding)), re.IGNORECASE).subn(neutral, data)


@dataclass(frozen=True)
class Finding:
    """A file inside an artifact that still names the builder."""

    where: str  # the artifact, then each nested member, joined by "!"
    needle: str

    def __str__(self) -> str:
        return f"{self.where}: holds {self.needle!r}"


# GitHub's account on its Linux machines: nobody's name, and a word Android's own class names hold. Its home folder is
# still looked for
HOSTED_ACCOUNT = "runner"


def needles(home: Path | None = None, user: str | None = None) -> dict[str, list[bytes]]:
    """What betrays the builder, each as it may be stored: the user name (the home folder's own name, the account's
    folder; Windows' display name can be shorter and too common a string to look for) and the home folder (both
    slash styles), in any case, in UTF-8 and in UTF-16, as Windows resources and Java class files keep text."""
    home = home or Path.home()
    user = user or home.name
    forms: dict[str, list[bytes]] = {}
    names = set() if user == HOSTED_ACCOUNT else {user}
    for needle in {*names, *slash_forms(home)}:
        lower = needle.lower()
        forms[needle] = [lower.encode("utf-8"), lower.encode("utf-16-le")]
    return forms


def _members(where: str, data: bytes) -> Iterator[tuple[str, bytes]]:
    """What to search in `data`: a plain file whole; a zip by its member names and comment (its stored bytes repeat
    its members'), then every member the same way, however deep the zips nest."""
    if not zipfile.is_zipfile(io.BytesIO(data)):
        yield where, data
        return
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        names = "\n".join(info.filename for info in archive.infolist())
        yield where, names.encode("utf-8") + b"\n" + archive.comment
        for info in archive.infolist():
            if not info.is_dir():
                yield from _members(f"{where}!{info.filename}", archive.read(info))


def scan_bytes(where: str, data: bytes, forms: dict[str, list[bytes]]) -> list[Finding]:
    findings = []
    for name, content in _members(where, data):
        lowered = content.lower()
        findings.extend(
            Finding(name, needle) for needle, encoded in forms.items() if any(e in lowered for e in encoded)
        )
    return findings


def scan(path: Path, home: Path | None = None, user: str | None = None) -> list[Finding]:
    """Every file in `path` (a file, or every file under a folder) that names the user or the home folder."""
    forms = needles(home, user)
    files = sorted(p for p in path.rglob("*") if p.is_file()) if path.is_dir() else [path]
    findings = []
    for file in files:
        findings.extend(scan_bytes(str(file), file.read_bytes(), forms))
    return findings


def check(path: Path) -> None:
    """Fails naming every finding in `path`; a clean artifact passes silently."""
    findings = scan(path)
    if findings:
        raise SystemExit(f"{path} names its builder:\n" + "\n".join(f"  {f}" for f in findings))
    _log.info("%s holds no build-machine path", path)


def main(argv: list[str]) -> None:
    if len(argv) < 2 or argv[0] != "scan":
        raise SystemExit(__doc__)
    for artifact in argv[1:]:
        check(Path(artifact))


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main(sys.argv[1:])
