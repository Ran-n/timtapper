#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 00:25:07.847183
Revised: 2026/12/10 23:13:38.579195

The Rust workspace's coverage gates and mutation run.

Usage: python packaging/rust_coverage.py lines | branches | raise <lines|branches>

- `lines`: `cargo llvm-cov --workspace` on the pinned compiler (target/llvm-cov-stable); fails under the line gate.
- `branches`: `cargo +nightly llvm-cov --branch` (target/llvm-cov-nightly); fails under the branch gate.
- `raise <mode>`: measures that mode and writes its whole-number total as the new gate; refuses to lower one.
(`packaging/rust_mutants.py` runs cargo mutants, from the same file.)

The gates, the files left out, the crates mutated or skipped and the mutants accepted (each left-out thing with why)
are in packaging/rust_coverage.toml. Each mode has its own target folder: the report reads every test program in the
folder, so a nightly run left in the pinned one skews its figure.
"""

import json
import logging
import math
import os
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CONFIG = ROOT / "packaging" / "rust_coverage.toml"
MODES = {
    "lines": {"toolchain": [], "flags": [], "folder": "llvm-cov-stable"},
    "branches": {"toolchain": ["+nightly"], "flags": ["--branch"], "folder": "llvm-cov-nightly"},
}
_log = logging.getLogger("packaging.rust_coverage")


class CoverageError(Exception):
    """A gate not met, a gate that would go down, or a run that failed."""


@dataclass(frozen=True)
class Config:
    """packaging/rust_coverage.toml: a gate per mode (percent), the files left out of the figures, the crates
    mutated and skipped, and the mutants accepted (patterns over `cargo mutants --list`'s names)."""

    gates: dict[str, int]
    excluded: tuple[str, ...]
    mutated: tuple[str, ...] = ()
    skipped: tuple[str, ...] = ()
    accepted: tuple[str, ...] = ()


def reasoned(entries: list[dict], key: str, what: str) -> tuple[str, ...]:
    """Each entry's `key`; every entry must say why."""
    for entry in entries:
        if not entry.get("why", "").strip():
            raise CoverageError(f"{entry.get(key)} is {what} without a reason")
    return tuple(entry[key] for entry in entries)


def load(path: Path = CONFIG) -> Config:
    """The gates and the rest; everything left out must say why."""
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    gates = data["gates"]
    if set(gates) != set(MODES):
        raise CoverageError(f"{path.name} must set exactly the gates {sorted(MODES)}, not {sorted(gates)}")
    mutants = data.get("mutants", {})
    return Config(
        gates=dict(gates),
        excluded=reasoned(data.get("exclude", []), "file", "left out of coverage"),
        mutated=tuple(mutants.get("packages", [])),
        skipped=reasoned(mutants.get("skip", []), "package", "skipped by mutants"),
        accepted=reasoned(mutants.get("accept", []), "mutant", "an accepted mutant"),
    )


def ignore_regex(excluded: tuple[str, ...]) -> str:
    """llvm-cov's `--ignore-filename-regex` for the left-out files, matching either slash."""
    return "|".join(re.escape(file).replace("/", r"[\\/]") for file in excluded)


def command(mode: str, config: Config) -> list[str]:
    """The cargo llvm-cov call for `mode`, printing the JSON summary."""
    spec = MODES[mode]
    call = ["cargo", *spec["toolchain"], "llvm-cov", "--workspace", *spec["flags"], "--json", "--summary-only"]
    if config.excluded:
        call += ["--ignore-filename-regex", ignore_regex(config.excluded)]
    return call


def total(summary: dict, mode: str) -> float:
    """The workspace's percentage for `mode` from llvm-cov's JSON summary."""
    return float(summary["data"][0]["totals"][mode]["percent"])


FAILURE_LINE = re.compile(r"error|FAILED|panicked|failures:|warning: ", re.IGNORECASE)
LINE_WIDTH = 400  # llvm-cov's report command is one line naming every test binary: cut, or it hides the reason


def why_it_failed(stderr: str) -> str:
    """The lines of a failed run that say why (errors, failed tests, panics), and its last lines, each cut short."""
    lines = stderr.splitlines()
    picked = [line for line in lines if FAILURE_LINE.search(line)][:60] + lines[-15:]
    return "\n".join(line if len(line) <= LINE_WIDTH else f"{line[:LINE_WIDTH]}…" for line in picked)


def measure(mode: str, config: Config, root: Path = ROOT) -> float:
    """Runs the tests under coverage in `mode`'s own target folder; the total in percent."""
    env = dict(os.environ, CARGO_LLVM_COV_TARGET_DIR=str(root / "target" / MODES[mode]["folder"]))
    done = subprocess.run(command(mode, config), cwd=root, env=env, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise CoverageError(f"cargo llvm-cov failed ({done.returncode}):\n{why_it_failed(done.stderr)}")
    return total(json.loads(done.stdout), mode)


def check(mode: str, reached: float, gate: int) -> None:
    """Fails when `reached` is under `gate`."""
    if reached < gate:
        raise CoverageError(f"{mode} coverage {reached:.2f} % is under the gate of {gate} %")


def raise_gate(path: Path, mode: str, reached: float) -> int:
    """Writes the whole-number part of `reached` as `mode`'s gate in `path`; a gate only goes up."""
    gate = load(path).gates[mode]
    new = math.floor(reached)
    if new < gate:
        raise CoverageError(f"{mode} coverage {reached:.2f} % would lower the gate of {gate} %: gates only go up")
    line = re.compile(rf"^{mode}[ \t]*=[ \t]*\d+(?=[ \t]*\r?$)", re.MULTILINE)
    text = path.read_bytes().decode("utf-8")  # as bytes: the file's line endings stay as they are
    if len(line.findall(text)) != 1:
        raise CoverageError(f"{path.name} must have one `{mode} = <percent>` line")
    path.write_bytes(line.sub(f"{mode} = {new}", text).encode("utf-8"))
    return new


def understood(argv: list[str]) -> bool:
    """Whether `argv` is one of the usage's forms."""
    return argv in ([[mode] for mode in MODES] + [["raise", mode] for mode in MODES])


def main(argv: list[str]) -> int:
    if not understood(argv):
        _log.error("usage: python packaging/rust_coverage.py lines | branches | raise <lines|branches>")
        return 2
    try:
        mode = argv[-1]
        config = load()
        reached = measure(mode, config)
        if argv[0] == "raise":
            _log.info("%s gate now %d %% (reached %.2f %%)", mode, raise_gate(CONFIG, mode, reached), reached)
            return 0
        check(mode, reached, config.gates[mode])
        _log.info("%s coverage %.2f %% meets the gate of %d %%", mode, reached, config.gates[mode])
        return 0
    except CoverageError as err:
        _log.error("%s", err)
        return 1


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)-8s] %(name)s: %(message)s")
    sys.exit(main(sys.argv[1:]))
