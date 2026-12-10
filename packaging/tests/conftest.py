#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/07 14:59:22.118936
Revised: 2026/12/10 23:09:17.743000

The plain app's fixtures (`plain_app.py`), shared by the tests that start it.
"""

import os
from pathlib import Path

import pytest

# imported inside the fixtures: only the Windows tests use them, and every packaging test collects this file


@pytest.fixture(scope="session")
def plain_built(tmp_path_factory) -> Path:
    """The plain debug app, built once per run and copied away at once: the self-update tests build the driven app
    into the same dx output folder (target/e2e), and a later copy from there was the driven one, which refuses to
    start on real data."""
    from plain_app import build, copy_of

    return copy_of(build(), tmp_path_factory.mktemp("plain") / "app").parent


@pytest.fixture
def program(plain_built, tmp_path) -> Path:
    """A copy of the plain app of its own, so a test's run can't touch another's."""
    from plain_app import copy_of

    return copy_of(plain_built, tmp_path / "app")


@pytest.fixture
def scratch():
    """A home for the run under %PUBLIC%, so no path on screen or in the log names the person running it."""
    from plain_app import remove_folder

    folder = Path(os.environ.get("PUBLIC", r"C:\Users\Public")) / f"timtapper-plain-{os.getpid()}"
    remove_folder(folder)
    folder.mkdir(parents=True)
    yield folder
    remove_folder(folder)
