#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 17:39:57.339403
Revised: 2026/12/13 17:39:57.339403

Appends a desktop build's `assets` folder to its exe, so the Windows release is one file that still has its stylesheets,
pictures and fonts: dx puts them beside the exe, where Dioxus looks for them, and the portable exe and the installer
carry only the exe. The app reads them back from its own file (crates/app/timtapper/src/bundle.rs, which documents the
layout: the files, an index of `<name>\t<offset>\t<length>` lines, the index's offset and length as little-endian
u64s, then the magic below).

Usage: python packaging/windows/appended_assets.py EXE ASSETS_DIR
"""

import logging
import struct
import sys
from pathlib import Path

MAGIC = b"TTASSET1"
_log = logging.getLogger("packaging.windows.appended_assets")


def files(folder: Path) -> list[tuple[str, Path]]:
    """Every file under `folder`, by its `/`-separated name relative to it, in name order."""
    found = [(path.relative_to(folder).as_posix(), path) for path in folder.rglob("*") if path.is_file()]
    for name, _ in found:
        if "\t" in name or "\n" in name:
            raise SystemExit(f"{folder}: {name!r} can't be named in the index")
    return sorted(found)


def append(exe: Path, folder: Path) -> int:
    """Appends every file in `folder` to `exe`, with its index; returns how many. An exe that already ends in the
    magic, or an empty folder, is refused: either means the build went wrong."""
    if not folder.is_dir():
        raise SystemExit(f"no assets folder beside the exe: {folder}")
    entries = files(folder)
    if not entries:
        raise SystemExit(f"{folder} is empty: the app would start without its stylesheets")
    with exe.open("r+b") as out:
        out.seek(-len(MAGIC), 2)
        if out.read(len(MAGIC)) == MAGIC:
            raise SystemExit(f"{exe} already carries its assets")
        out.seek(0, 2)
        index = []
        for name, path in entries:
            data = path.read_bytes()
            index.append(f"{name}\t{out.tell()}\t{len(data)}\n")
            out.write(data)
        offset, text = out.tell(), "".join(index).encode("utf-8")
        out.write(text)
        out.write(struct.pack("<QQ", offset, len(text)) + MAGIC)
    _log.info("%s: %d assets appended from %s", exe.name, len(entries), folder)
    return len(entries)


def read_index(exe: Path) -> dict[str, tuple[int, int]]:
    """The appended files' offsets and lengths, by name, as the app reads them; empty when there are none."""
    data = exe.read_bytes()
    if not data.endswith(MAGIC):
        return {}
    offset, length = struct.unpack("<QQ", data[-24:-8])
    lines = data[offset : offset + length].decode("utf-8").splitlines()
    return {name: (int(at), int(size)) for name, at, size in (line.split("\t") for line in lines)}


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    append(Path(sys.argv[1]), Path(sys.argv[2]))
