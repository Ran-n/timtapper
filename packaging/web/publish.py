#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/10 21:24:55.321738
Revised: 2026/12/20 22:45:25.271034

Publish the built web release to the three Pages hosts: each remote's `pages` branch gets the site as its single
commit (a build output, so no history), prepared for its host.

- github: the copy built for the domain root (`build.py --root`, target/web-site-root), with a CNAME file naming
  timtapper.breren.com; served at https://timtapper.breren.com/.
- gitlab: the release's site (target/web-site, under /timtapper/), with a `.gitlab-ci.yml` whose `pages: true` job
  publishes the files as they are; served at https://ran-n.gitlab.io/timtapper/.
- codeberg: the release's site as it is; served at https://ran-n.codeberg.page/timtapper/.

Both sites must be built from the same version, the one given. Publish after the release, from its tag.

Usage: python packaging/web/publish.py X.Y.Z [--remote NAME ...]
"""

import argparse
import logging
import re
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SITE = ROOT / "target" / "web-site"
ROOT_SITE = ROOT / "target" / "web-site-root"
PAGES_BRANCH = "pages"
VERSION_META = re.compile(r'<meta name="timtapper-version" content="([^"]+)">')

GITLAB_CI = """\
# the built site (packaging/web/publish.py), published by GitLab Pages as it is: by GitLab's own runners, or, when its
# free minutes are used up, by a runner in GitHub's gitlab-pages workflow (packaging/web/gitlab_fallback.py), which
# starts the pipeline with PAGES_ON=github
.publish:
  pages: true
  image: busybox
  script:
    - mkdir .public
    - cp -r $(ls -A | grep -vx -e .public -e .git -e .gitlab-ci.yml) .public/
    - mv .public public
  artifacts:
    paths: [public]

pages:
  extends: .publish
  rules:
    - if: $CI_COMMIT_BRANCH == "pages" && $PAGES_ON != "github"

pages-github:
  extends: .publish
  tags: [github]
  rules:
    - if: $CI_COMMIT_BRANCH == "pages" && $PAGES_ON == "github"
"""

_log = logging.getLogger("packaging.web.publish")


@dataclass(frozen=True)
class PagesHost:
    """How one remote's Pages serves the site: which built site, on its own `domain` (written to CNAME) if it has
    one, and through a GitLab CI `pages` job if `ci_job`."""

    site: Path
    domain: str | None = None
    ci_job: bool = False


PAGES_HOSTS = {
    "github": PagesHost(ROOT_SITE, domain="timtapper.breren.com"),
    "gitlab": PagesHost(SITE, ci_job=True),
    "codeberg": PagesHost(SITE),
}


class PublishError(RuntimeError):
    pass


def site_version(site: Path) -> str:
    """The version the built `site`'s page says it is."""
    index = site / "index.html"
    if not index.is_file():
        raise PublishError(f"no built site in {site}: run packaging/web/build.py first")
    found = VERSION_META.search(index.read_text(encoding="utf-8"))
    if not found:
        raise PublishError(f"{index} says no version: not a site packaging/web/build.py staged")
    return found.group(1)


def prepare_for(work: Path, host: PagesHost) -> None:
    if host.domain:
        (work / "CNAME").write_text(f"{host.domain}\n", encoding="utf-8")
    if host.ci_job:
        (work / ".gitlab-ci.yml").write_text(GITLAB_CI, encoding="utf-8", newline="\n")


def _git(cwd: Path, *args: str) -> str:
    result = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=False)
    if result.returncode:
        raise PublishError(f"git {args[0]} failed: {result.stderr.strip()}")
    return result.stdout.strip()


def publish(version: str, hosts: dict[str, PagesHost], repo: Path = ROOT) -> None:
    """Force-push each host's site, prepared for it, as the single commit of its remote's `pages` branch."""
    for host in hosts.values():
        built = site_version(host.site)
        if built != version:
            raise PublishError(f"{host.site} is version {built}, not {version}: build it again")
    for remote, host in hosts.items():
        url = _git(repo, "remote", "get-url", remote)
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "site"
            shutil.copytree(host.site, work)
            prepare_for(work, host)
            _git(work, "init", "-q", "-b", PAGES_BRANCH)
            _git(work, "add", "-A")
            _git(work, "commit", "-q", "-m", f"[B] web {version}")
            _git(work, "push", "-q", "-f", url, f"HEAD:{PAGES_BRANCH}")
        _log.info("published web %s to %s/%s (%s)", version, remote, PAGES_BRANCH, host.domain or host.site.name)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Publish the built web release to the Pages hosts.")
    parser.add_argument("version")
    parser.add_argument("--remote", action="append", choices=sorted(PAGES_HOSTS), help="default: every host")
    args = parser.parse_args(argv)
    logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)-8s] %(name)s: %(message)s")
    hosts = {name: PAGES_HOSTS[name] for name in (args.remote or PAGES_HOSTS)}
    try:
        publish(args.version, hosts)
    except PublishError as error:
        _log.error("%s", error)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
