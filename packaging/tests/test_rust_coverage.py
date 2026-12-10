#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 00:25:07.874612
Revised: 2026/12/10 23:13:38.607561

The coverage gates (packaging/rust_coverage.py): read from rust_coverage.toml, failed under, met at, and never lowered.
"""

import re
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import rust_coverage as gates  # packaging/rust_coverage.py, found through the path above
from rust_coverage import Config, CoverageError, check, command, ignore_regex, load, raise_gate, total, why_it_failed

GATES = """# a comment kept by `raise`
[gates]
lines = 95

branches = 90

[[exclude]]
file = "crates/platform/share_sheet/src/windows.rs"
why = "the Windows share window needs a person to pick a target"
"""


@pytest.fixture
def config_file(tmp_path: Path) -> Path:
    path = tmp_path / "rust_coverage.toml"
    path.write_text(GATES, encoding="utf-8")
    return path


def test_the_gates_and_left_out_files_are_read(config_file):
    assert load(config_file) == Config(
        gates={"lines": 95, "branches": 90}, excluded=("crates/platform/share_sheet/src/windows.rs",)
    )


def test_the_projects_own_gate_file_reads():
    config = load()
    assert set(config.gates) == {"lines", "branches"}
    assert all(0 < gate <= 100 for gate in config.gates.values())


def test_a_file_left_out_without_a_reason_is_refused(config_file):
    config_file.write_text(
        GATES.replace('why = "the Windows share window needs a person to pick a target"', 'why = " "')
    )
    with pytest.raises(CoverageError, match="without a reason"):
        load(config_file)


def test_a_missing_gate_is_refused(config_file):
    config_file.write_text(GATES.replace("branches = 90\n", ""), encoding="utf-8")
    with pytest.raises(CoverageError, match="exactly the gates"):
        load(config_file)


def test_under_the_gate_fails():
    with pytest.raises(CoverageError, match=r"94\.99 % is under the gate of 95 %"):
        check("lines", 94.99, 95)


def test_at_the_gate_passes():
    check("lines", 95.0, 95)
    check("branches", 97.3, 90)


def test_a_gate_goes_up_to_the_whole_number_reached(config_file):
    assert raise_gate(config_file, "lines", 97.86) == 97
    text = config_file.read_text(encoding="utf-8")
    assert "lines = 97" in text and "branches = 90" in text and "# a comment kept" in text


def test_a_gate_is_never_lowered(config_file):
    with pytest.raises(CoverageError, match="gates only go up"):
        raise_gate(config_file, "branches", 89.9)
    assert config_file.read_text(encoding="utf-8") == GATES


def test_the_total_is_read_from_the_json_summary():
    summary = {"data": [{"totals": {"lines": {"percent": 96.5}, "branches": {"percent": 91.25}}}]}
    assert (total(summary, "lines"), total(summary, "branches")) == (96.5, 91.25)


def test_left_out_files_match_with_either_slash():
    pattern = re.compile(ignore_regex(("crates/platform/share_sheet/src/windows.rs",)))
    assert pattern.search(r"D:\w\crates\platform\share_sheet\src\windows.rs")
    assert pattern.search("/w/crates/platform/share_sheet/src/windows.rs")
    assert not pattern.search("/w/crates/platform/share_sheet/src/lib.rs")


def test_each_mode_has_its_own_call():
    config = Config(gates={"lines": 1, "branches": 1}, excluded=())
    assert command("lines", config) == ["cargo", "llvm-cov", "--workspace", "--json", "--summary-only"]
    branches = command("branches", config)
    assert branches[:2] == ["cargo", "+nightly"] and "--branch" in branches


def test_only_the_usages_forms_are_understood():
    assert gates.main(["lines", "extra"]) == 2
    assert gates.main(["raise"]) == 2
    assert gates.main(["raise", "regions"]) == 2
    assert gates.main([]) == 2


def test_a_gate_is_raised_in_a_file_with_windows_line_endings(config_file):
    config_file.write_bytes(GATES.replace("\n", "\r\n").encode("utf-8"))
    raise_gate(config_file, "branches", 93.2)
    expected = GATES.replace("branches = 90", "branches = 93").replace("\n", "\r\n")
    assert config_file.read_bytes() == expected.encode("utf-8")


def test_a_failed_run_says_why_above_its_long_report_command():
    report = "llvm-cov report " + " ".join(f"-object target/deps/t{n}.exe" for n in range(500))
    stderr = "\n".join([
        "   Compiling x",
        "error: test failed, to rerun pass `-p timtapper-storage --test write`",
        report,
    ])
    said = why_it_failed(stderr)
    assert said.splitlines()[0] == "error: test failed, to rerun pass `-p timtapper-storage --test write`"
    assert max(len(line) for line in said.splitlines()) <= 401
