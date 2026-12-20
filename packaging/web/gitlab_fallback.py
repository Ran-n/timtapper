#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 22:45:10.114560
Revised: 2026/12/20 22:45:10.114560

GitLab Pages through a GitHub runner, only while GitLab's free compute minutes are used up: GitLab drops the `pages`
job with `ci_quota_exceeded` then, and its 400 monthly minutes reset only on the 1st. The `gitlab-pages` GitHub
workflow runs this daily and on request; when the newest `pages` pipeline died that way, it starts a new one with
`PAGES_ON=github`, whose only job (`pages-github` in publish.py's GITLAB_CI) is tagged `github`, so no GitLab runner
takes it, and the workflow's own GitLab runner runs it. A pipeline that failed for any other reason is an error for a
person; anything else (passed, running, never published) needs nothing.

Reading pipelines needs no token (the project is public); starting one needs the pipeline trigger token.

Usage:
  python packaging/web/gitlab_fallback.py check          # prints action=none|trigger|run for $GITHUB_OUTPUT
  python packaging/web/gitlab_fallback.py trigger        # reads the trigger token from $GITLAB_PAGES_TRIGGER
  python packaging/web/gitlab_fallback.py wait           # waits for the newest pages pipeline to pass
"""

import json
import logging
import os
import sys
import time
import urllib.parse
import urllib.request
from typing import Any

API = "https://gitlab.com/api/v4/projects/87493519"  # Ran-n/timtapper
BRANCH = "pages"
QUOTA = "ci_quota_exceeded"
UNFINISHED = {"created", "waiting_for_resource", "preparing", "pending", "running", "scheduled"}
_log = logging.getLogger("packaging.web.gitlab_fallback")


class FallbackError(RuntimeError):
    """A pages pipeline failed for a reason the fallback can't help with."""


def _get(path: str) -> Any:
    with urllib.request.urlopen(f"{API}{path}", timeout=30) as response:
        return json.load(response)


def newest_pipeline() -> dict | None:
    found = _get(f"/pipelines?ref={BRANCH}&per_page=1&order_by=id&sort=desc")
    return found[0] if found else None


def failure_reasons(pipeline_id: int) -> set[str]:
    return {
        job.get("failure_reason") or "" for job in _get(f"/pipelines/{pipeline_id}/jobs") if job["status"] == "failed"
    }


def action(pipeline: dict | None, reasons: set[str]) -> str:
    """What the newest pages pipeline needs: `trigger` a GitHub-run one, `run` the runner for one already waiting for
    it (a triggered pipeline left pending), or `none`."""
    if pipeline is None or pipeline["status"] in {"success", "canceled", "skipped", "manual"}:
        return "none"
    if pipeline["status"] in UNFINISHED:
        return "run" if pipeline["source"] == "trigger" and pipeline["status"] == "pending" else "none"
    if QUOTA in reasons:
        return "trigger"
    raise FallbackError(f"pages pipeline {pipeline['id']} failed: {sorted(reasons)} ({pipeline['web_url']})")


def check() -> str:
    pipeline = newest_pipeline()
    reasons = failure_reasons(pipeline["id"]) if pipeline and pipeline["status"] == "failed" else set()
    found = action(pipeline, reasons)
    _log.info("newest pages pipeline: %s, action %s", pipeline and pipeline["status"], found)
    return found


def trigger(token: str) -> int:
    body = urllib.parse.urlencode({"token": token, "ref": BRANCH, "variables[PAGES_ON]": "github"}).encode()
    with urllib.request.urlopen(urllib.request.Request(f"{API}/trigger/pipeline", data=body), timeout=30) as response:
        started = json.load(response)
    _log.info("started pages pipeline %s for the GitHub runner", started["id"])
    return started["id"]


def wait(minutes: int = 15) -> None:
    """Until the newest pages pipeline passes; a failure or the time running out is an error."""
    deadline = time.monotonic() + minutes * 60
    while time.monotonic() < deadline:
        pipeline = newest_pipeline()
        if pipeline and pipeline["status"] == "success":
            _log.info("pages pipeline %s passed: GitLab Pages is up to date", pipeline["id"])
            return
        if pipeline and pipeline["status"] not in UNFINISHED:
            raise FallbackError(f"pages pipeline {pipeline['id']} ended {pipeline['status']} ({pipeline['web_url']})")
        time.sleep(10)
    raise FallbackError(f"the pages pipeline didn't finish in {minutes} minutes")


def main(argv: list[str]) -> int:
    logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)-8s] %(name)s: %(message)s")
    try:
        if argv == ["check"]:
            print(f"action={check()}")
        elif argv == ["trigger"]:
            trigger(os.environ["GITLAB_PAGES_TRIGGER"])
        elif argv == ["wait"]:
            wait()
        else:
            _log.error("usage: gitlab_fallback.py check|trigger|wait")
            return 2
    except FallbackError as error:
        _log.error("%s", error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
