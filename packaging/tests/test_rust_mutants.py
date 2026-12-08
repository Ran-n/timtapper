#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 00:39:28.421967
Revised: 2026/12/08 16:05:13.361820

The mutation run's setup (packaging/rust_mutants.py): every crate is mutated or skipped with a reason, and the call
names the crates, the left-out files and the accepted mutants.
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from rust_coverage import Config, CoverageError, load  # noqa: E402 - packaging/, found through the path above
from rust_mutants import MUTANT_JOBS, check_mutated, main, mutants_command, workspace_crates  # noqa: E402


def config(**kwargs) -> Config:
    return Config(gates={"lines": 1, "branches": 1}, excluded=(), **kwargs)


def test_the_projects_file_mutates_or_skips_every_crate_once():
    check_mutated(load(), workspace_crates())


def test_the_workspaces_crates_are_found_by_package_name():
    crates = workspace_crates()
    assert {"timtapper", "timtapper-updater", "timtapper-ui-shared"} <= crates
    assert "timtapper-asset-name" not in crates, "a program's name, not a crate's"


@pytest.mark.parametrize(
    ("named", "said"),
    [
        ({"mutated": ("a",), "skipped": ()}, "missing ['b']"),
        ({"mutated": ("a", "b", "c"), "skipped": ()}, "unknown ['c']"),
        ({"mutated": ("a", "b"), "skipped": ("b",)}, "twice ['b']"),
    ],
)
def test_a_crate_missed_unknown_or_named_twice_is_refused(named, said):
    with pytest.raises(CoverageError, match=said.replace("[", r"\[").replace("]", r"\]")):
        check_mutated(config(**named), {"a", "b"})


def test_a_skipped_crate_or_accepted_mutant_without_a_reason_is_refused(tmp_path):
    base = '[gates]\nlines = 1\nbranches = 1\n[mutants]\npackages = ["a"]\n'
    for extra, said in [
        ('[[mutants.skip]]\npackage = "b"\nwhy = ""\n', "b is skipped by mutants without a reason"),
        ('[[mutants.accept]]\nmutant = "replace x"\n', "replace x is an accepted mutant without a reason"),
    ]:
        path = tmp_path / "rust_coverage.toml"
        path.write_text(base + extra, encoding="utf-8")
        with pytest.raises(CoverageError, match=said):
            load(path)


def test_the_call_names_the_crates_left_out_files_and_accepted_mutants():
    call = mutants_command(
        Config(
            gates={"lines": 1, "branches": 1},
            excluded=("crates/x/src/main.rs",),
            mutated=("a", "b"),
            accepted=("replace c -> bool with true",),
        ),
        Path("out"),
    )
    assert call[:2] == ["cargo", "mutants"]
    assert call[call.index("--jobs") + 1] == str(MUTANT_JOBS)
    assert "--in-place" not in call, "each job builds in its own copy"
    pairs = list(zip(call, call[1:], strict=False))
    assert ("--package", "a") in pairs and ("--package", "b") in pairs
    assert ("--exclude", "crates/x/src/main.rs") in pairs
    assert ("--exclude-re", "replace c -> bool with true") in pairs
    assert ("--output", "out") in pairs
    assert "--test" not in call, "no test program is left out"


def test_help_says_what_the_run_does_and_runs_nothing(monkeypatch, capsys):
    """The run takes hours: `--help` must never start it."""
    monkeypatch.setattr("rust_mutants.mutants", lambda *_: pytest.fail("--help started the run"))
    with pytest.raises(SystemExit) as exited:
        main(["--help"])
    assert exited.value.code == 0
    assert "cargo mutants" in capsys.readouterr().out


def test_an_unknown_argument_is_refused_before_the_run(monkeypatch):
    monkeypatch.setattr("rust_mutants.mutants", lambda *_: pytest.fail("an unknown argument started the run"))
    with pytest.raises(SystemExit) as exited:
        main(["--fast"])
    assert exited.value.code == 2


def test_files_narrow_the_call_to_their_globs(tmp_path):
    call = mutants_command(config(mutated=("a",), skipped=()), tmp_path, ("crates/x/src/*.rs", "y.rs"))
    assert call[-4:] == ["--file", "crates/x/src/*.rs", "--file", "y.rs"]
    assert "--file" not in mutants_command(config(mutated=("a",), skipped=()), tmp_path)


def test_file_arguments_reach_the_run(monkeypatch):
    asked = {}
    monkeypatch.setattr("rust_mutants.mutants", lambda config, files=(): asked.setdefault("files", files) and [])
    assert main(["--file", "a.rs", "--file", "b.rs"]) == 0
    assert asked["files"] == ("a.rs", "b.rs")
