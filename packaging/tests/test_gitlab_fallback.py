#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 22:45:55.839206
Revised: 2026/12/20 22:50:28.106492

packaging/web/gitlab_fallback.py: GitHub publishes GitLab Pages only when GitLab dropped the job for want of compute
minutes; a pages pipeline that passed, runs or was never made needs nothing, and any other failure is an error. And
the pages branch's CI file gives the job to GitLab's runners unless the pipeline asks for the GitHub one.
"""

import importlib.util
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]


def load(name: str, path: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module  # dataclasses look the module up by name
    spec.loader.exec_module(module)
    return module


fallback = load("gitlab_fallback", "packaging/web/gitlab_fallback.py")
publish = load("web_publish_ci", "packaging/web/publish.py")


def pipeline(status: str, source: str = "push") -> dict:
    return {"id": 7, "status": status, "source": source, "web_url": "https://gitlab.example/p/7"}


@pytest.mark.parametrize("status", ["success", "running", "created", "canceled", "skipped"])
def test_a_pipeline_that_passed_or_is_on_its_way_needs_nothing(status):
    assert fallback.action(pipeline(status), set()) == "none"


def test_no_pages_pipeline_at_all_needs_nothing():
    assert fallback.action(None, set()) == "none"


def test_a_job_dropped_for_want_of_minutes_is_run_on_github():
    assert fallback.action(pipeline("failed"), {fallback.QUOTA}) == "trigger"


def test_a_github_pipeline_left_waiting_gets_its_runner_but_a_pushed_one_waits_for_gitlab():
    assert fallback.action(pipeline("pending", source="trigger"), set()) == "run"
    assert fallback.action(pipeline("pending", source="push"), set()) == "none"


def test_any_other_failure_is_an_error_for_a_person():
    with pytest.raises(fallback.FallbackError, match="script_failure"):
        fallback.action(pipeline("failed"), {"script_failure"})


def jobs() -> dict[str, str]:
    """publish.py's CI file as job name -> its lines (blocks are separated by a blank line; no YAML parser needed)."""
    blocks = [
        "\n".join(line for line in block.splitlines() if not line.startswith("#"))
        for block in publish.GITLAB_CI.split("\n\n")
    ]
    return {block.split(":", 1)[0]: block for block in blocks}


def rule_matches(job: str, variables: dict) -> bool:
    """Whether the job's one `- if:` rule holds, for the `==`/`!=` comparisons joined by `&&` that the file uses."""
    (rule,) = [line.split("- if:", 1)[1] for line in job.splitlines() if "- if:" in line]
    for check in rule.split("&&"):
        name, op, value = check.split()
        if (variables.get(name.lstrip("$"), "") == value.strip('"')) != (op == "=="):
            return False
    return True


def test_the_pages_job_goes_to_gitlab_unless_the_pipeline_asks_for_github():
    found = jobs()
    assert "pages: true" in found[".publish"]
    assert "tags:" not in found["pages"] and "tags: [github]" in found["pages-github"]
    pushed = {"CI_COMMIT_BRANCH": "pages"}
    from_github = {"CI_COMMIT_BRANCH": "pages", "PAGES_ON": "github"}
    assert rule_matches(found["pages"], pushed) and not rule_matches(found["pages-github"], pushed)
    assert rule_matches(found["pages-github"], from_github) and not rule_matches(found["pages"], from_github)
    assert not rule_matches(found["pages"], {"CI_COMMIT_BRANCH": "main"})
