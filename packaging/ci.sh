#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/10 21:15:03.448620
#+ Revised: 	2026/12/10 21:15:03.448620
# ------------------------------------------------------------------------------

# The checks of the Python tooling (packaging/, tests/rendered_rust/) that every CI runs, and the same ones to run
# locally before pushing: a locked install, format, lint, then the default test run (the markers that drive a built
# app stay out, pyproject.toml's addopts).
set -euo pipefail

uv sync --locked
uv run ruff format --check .
uv run ruff check .
uv run pytest
