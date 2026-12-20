#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 00:39:28.393279
Revised: 2026/12/20 12:27:08.812210

The Rust workspace's mutation run, before each release: `cargo mutants` over the crates packaging/rust_coverage.toml
mutates, in a copy of the workspace (an interrupted run can leave a mutant in the source it runs in), without the files
left out of coverage and the mutants accepted there. Lists every missed mutant and fails when there is one: each gets a
test, or is accepted in rust_coverage.toml with why.

Usage: python packaging/rust_mutants.py [--file GLOB]...

`--file` mutates only the files matching each glob (cargo mutants' own `--file`), to check new tests quickly; a
release needs the whole run.
"""

import argparse
import logging
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

from rust_coverage import ROOT, Config, CoverageError, load

# mutants built and tested at once: about 2,400 mutants take hours one by one; each job holds a build in memory
MUTANT_JOBS = 3
# what the copy leaves out: build output and caches, never sources
NOT_COPIED = shutil.ignore_patterns("target", "dist", ".git", "__pycache__", "node_modules", "mutants.out*", ".venv")
_log = logging.getLogger("packaging.rust_mutants")


def workspace_crates(root: Path = ROOT) -> set[str]:
    """Every crate's package name (crates/<layer>/<crate>/Cargo.toml)."""
    return {
        tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]["name"]
        for manifest in (root / "crates").glob("*/*/Cargo.toml")
    }


def check_mutated(config: Config, crates: set[str]) -> None:
    """Every crate is mutated or skipped with a reason, once, and nothing else is named."""
    named = [*config.mutated, *config.skipped]
    twice = {crate for crate in named if named.count(crate) > 1}
    if twice or set(named) != crates:
        raise CoverageError(
            f"mutants must name each crate once: missing {sorted(crates - set(named))}, "
            f"unknown {sorted(set(named) - crates)}, twice {sorted(twice)}"
        )


def mutants_command(config: Config, output: Path, files: tuple[str, ...] = ()) -> list[str]:
    """The cargo mutants call: the mutated crates, without the left-out files and accepted mutants, `MUTANT_JOBS` at
    a time (each job builds in its own copy, which cargo mutants makes from the copy `mutants` made). Every test
    program of a mutated crate runs: nothing is narrowed with `--test`, so no program that covers the code is left
    out. `files` narrows the run to the files matching those globs."""
    call = ["cargo", "mutants", "--no-shuffle", "--jobs", str(MUTANT_JOBS), "--output", str(output)]
    for crate in config.mutated:
        call += ["--package", crate]
    for file in config.excluded:
        call += ["--exclude", file]
    for pattern in config.accepted:
        call += ["--exclude-re", pattern]
    for glob in files:
        call += ["--file", glob]
    return call


def mutants(config: Config, root: Path = ROOT, files: tuple[str, ...] = ()) -> list[str]:
    """`cargo mutants` in a copy of the workspace (only `files`' globs, when given); the missed mutants."""
    check_mutated(config, workspace_crates(root))
    with tempfile.TemporaryDirectory(prefix="timtapper-mutants-") as scratch:
        copy = Path(scratch) / "workspace"
        _log.info("copying the workspace to %s (left behind if the run is killed)", copy)
        shutil.copytree(root, copy, ignore=NOT_COPIED)
        output = Path(scratch) / "out"
        done = subprocess.run(mutants_command(config, output, files), cwd=copy, check=False)
        missed_file = output / "mutants.out" / "missed.txt"
        missed = missed_file.read_text(encoding="utf-8").splitlines() if missed_file.is_file() else []
        # 0 all caught, 2 some missed, 3 timeouts; anything else is a failed run
        if done.returncode not in (0, 2, 3):
            raise CoverageError(f"cargo mutants failed ({done.returncode})")
        return [line for line in missed if line.strip()]


def main(argv: list[str] | None = None) -> int:
    """Runs the mutants; `--help` only says what the run does (it takes hours)."""
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--file", action="append", default=[], help="mutate only the files matching this glob")
    files = tuple(parser.parse_args(argv).file)
    try:
        missed = mutants(load(), files=files)
    except CoverageError as err:
        _log.error("%s", err)
        return 1
    for line in missed:
        _log.error("missed mutant: %s", line)
    _log.info("%d missed mutants", len(missed))
    return 1 if missed else 0


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)-8s] %(name)s: %(message)s")
    sys.exit(main())
