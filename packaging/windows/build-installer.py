#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 02:40:51.615776
Revised: 2026/12/13 17:40:59.237708

Build the Windows release: the portable exe (one file, installs nothing) and the per-user installer, each scanned
for build-machine paths, with its BLAKE3 checksum and release signature.

The exe is dx's release build with `TIMTAPPER_RELEASE_TARGET=windows-x86_64` (so its updater knows which file to
fetch) and packaging/release_env.py's path remaps; the installer (Inno Setup 6, timtapper.iss) installs that same
exe as timtapper.exe. dx leaves the stylesheets, pictures and fonts in an `assets` folder beside the exe; they are
appended to it (appended_assets.py), since both forms ship that one file.

Usage: python packaging/windows/build-installer.py [--version X.Y.Z] [--exe PATH] [--out DIR] [--unsigned]
  --version  default: the workspace's (Cargo.toml)
  --exe      an already built exe, with dx's `assets` folder beside it (skips the build)
  --out      default: dist/
  --unsigned no .minisig (a local test build)
Needs Inno Setup 6 (winget install JRSoftware.InnoSetup).
"""

import argparse
import logging
import os
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
from appended_assets import append  # packaging/windows/ and packaging/, found through the paths above

import release_env
from release_files import finish

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
APP = ROOT / "crates" / "app" / "timtapper"
BUILT = ROOT / "target" / "dx" / "timtapper" / "release" / "windows" / "app" / "timtapper.exe"
_log = logging.getLogger("packaging.windows.build_installer")


def workspace_version() -> str:
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]


def portable_name(version: str) -> str:
    return f"timtapper-{version}-windows-x86_64-portable.exe"


def setup_base(version: str) -> str:
    return f"timtapper-{version}-windows-x86_64-setup"


def find_iscc() -> Path:
    """Inno Setup's compiler: on PATH, else where the per-user or the machine-wide install puts it."""
    if found := shutil.which("ISCC"):
        return Path(found)
    local, machine = os.environ.get("LOCALAPPDATA"), os.environ.get("PROGRAMFILES(X86)")
    candidates = [Path(local) / "Programs" / "Inno Setup 6"] if local else []
    candidates += [Path(machine) / "Inno Setup 6"] if machine else []
    for folder in candidates:
        if (folder / "ISCC.exe").is_file():
            return folder / "ISCC.exe"
    raise SystemExit("no Inno Setup compiler (ISCC.exe): winget install JRSoftware.InnoSetup")


def build_exe() -> Path:
    env = {**release_env.release_env(), "TIMTAPPER_RELEASE_TARGET": "windows-x86_64"}
    command = ["dx", "build", "--platform", "desktop", "--release"]
    _log.info("+ %s", " ".join(command))
    subprocess.run(command, cwd=APP, check=True, env=env)
    if not BUILT.is_file():
        raise SystemExit(f"dx left no {BUILT}")
    return BUILT


def license_copy(out: Path) -> Path:
    """Inno Setup reads a .txt without a byte-order mark as ANSI, garbling LICENSE's non-ASCII text."""
    copy = out / "LICENSE.txt"
    copy.write_text((ROOT / "LICENSE").read_text(encoding="utf-8"), encoding="utf-8-sig")
    return copy


def build_installer(iscc: Path, program: Path, version: str, *, out: Path) -> Path:
    scratch = ROOT / "target" / "installer"
    scratch.mkdir(parents=True, exist_ok=True)
    defines = {
        "AppVersion": version,
        "ProgramFile": program,
        "LicenseFile": license_copy(scratch),
        "OutputDir": out,
        "OutputBase": setup_base(version),
    }
    command = [str(iscc), "/Q", *(f"/D{name}={value}" for name, value in defines.items()), str(HERE / "timtapper.iss")]
    subprocess.run(command, check=True)
    installer = out / f"{setup_base(version)}.exe"
    if not installer.is_file():
        raise SystemExit(f"ISCC left no {installer}")
    return installer


def main() -> None:
    parser = argparse.ArgumentParser(description="Build the Windows portable exe and installer.")
    parser.add_argument("--version", default=workspace_version())
    parser.add_argument("--exe", type=Path)
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    parser.add_argument("--unsigned", action="store_true")
    args = parser.parse_args()
    iscc = find_iscc()  # before the long build, so a missing Inno Setup fails at once
    exe = args.exe or build_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    portable = args.out / portable_name(args.version)
    shutil.copyfile(exe, portable)
    release_env.scrub(portable)  # the asset paths dx needed only while it bundled
    append(portable, exe.parent / "assets")  # one file: dx's assets folder rides inside the exe
    release_env.check(portable)  # before it is signed or packed: a leaked path never ships
    installer = build_installer(iscc, portable, args.version, out=args.out)
    release_env.check(installer)
    finish([portable, installer], signed=not args.unsigned)
    for path in (portable, installer):
        print(path)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main()
