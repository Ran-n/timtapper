#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/10 21:24:55.356270
Revised: 2026/12/20 02:44:18.460822

packaging/web/publish.py: each remote's `pages` branch gets its host's site as one commit, prepared for the host
(GitHub's domain, GitLab's Pages job), and a site of another version is refused before anything is pushed. Pushed to
local bare repositories, never a forge.
"""

import importlib.util
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
_SPEC = importlib.util.spec_from_file_location("web_publish", ROOT / "packaging" / "web" / "publish.py")
publish = importlib.util.module_from_spec(_SPEC)
sys.modules["web_publish"] = publish  # dataclasses look the module up by name
_SPEC.loader.exec_module(publish)


def git(cwd: Path, *args: str) -> str:
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def built_site(folder: Path, version: str) -> Path:
    folder.mkdir(parents=True)
    (folder / "index.html").write_text(f'<html><head><meta name="timtapper-version" content="{version}">', "utf-8")
    (folder / "sw.js").write_text("// worker", encoding="utf-8")
    return folder


@pytest.fixture
def repo(tmp_path, monkeypatch) -> Path:
    """A working repository whose `github`, `gitlab` and `codeberg` remotes are bare repositories. Its commits get a
    test identity: a CI runner has no git user."""
    for who in ("AUTHOR", "COMMITTER"):
        monkeypatch.setenv(f"GIT_{who}_NAME", "timtapper tests")
        monkeypatch.setenv(f"GIT_{who}_EMAIL", "tests@timtapper.invalid")
    work = tmp_path / "work"
    work.mkdir()
    git(work, "init", "-q")
    for name in ("github", "gitlab", "codeberg"):
        bare = tmp_path / f"{name}.git"
        git(tmp_path, "init", "-q", "--bare", str(bare))
        git(work, "remote", "add", name, str(bare))
    return work


def pages_files(tmp_path: Path, remote: str) -> list[str]:
    return sorted(git(tmp_path / f"{remote}.git", "ls-tree", "-r", "--name-only", "pages").splitlines())


def test_each_host_gets_its_site_prepared_for_it_as_one_commit(repo, tmp_path):
    root_site, site = built_site(tmp_path / "root", "2.0.0"), built_site(tmp_path / "site", "2.0.0")
    hosts = {
        "github": publish.PagesHost(root_site, domain="timtapper.breren.com"),
        "gitlab": publish.PagesHost(site, ci_job=True),
        "codeberg": publish.PagesHost(site),
    }
    publish.publish("2.0.0", hosts, repo)
    assert pages_files(tmp_path, "github") == ["CNAME", "index.html", "sw.js"]
    assert git(tmp_path / "github.git", "show", "pages:CNAME") == "timtapper.breren.com"
    assert pages_files(tmp_path, "gitlab") == [".gitlab-ci.yml", "index.html", "sw.js"]
    assert "pages: true" in git(tmp_path / "gitlab.git", "show", "pages:.gitlab-ci.yml")
    assert pages_files(tmp_path, "codeberg") == ["index.html", "sw.js"]
    for remote in ("github", "gitlab", "codeberg"):
        assert git(tmp_path / f"{remote}.git", "log", "--format=%s", "pages") == "[B] web 2.0.0"


def test_a_site_of_another_version_is_refused_before_anything_is_pushed(repo, tmp_path):
    hosts = {
        "codeberg": publish.PagesHost(built_site(tmp_path / "site", "2.0.0")),
        "github": publish.PagesHost(built_site(tmp_path / "root", "1.9.9"), domain="timtapper.breren.com"),
    }
    with pytest.raises(publish.PublishError, match="is version 1.9.9, not 2.0.0"):
        publish.publish("2.0.0", hosts, repo)
    assert git(tmp_path / "codeberg.git", "branch", "--list") == ""


def test_a_missing_site_says_to_build_it(tmp_path):
    with pytest.raises(publish.PublishError, match="run packaging/web/build.py first"):
        publish.site_version(tmp_path / "nothing")


def test_the_hosts_are_github_at_the_domain_root_and_the_others_under_timtapper():
    assert publish.PAGES_HOSTS["github"].site == publish.ROOT_SITE
    assert publish.PAGES_HOSTS["github"].domain == "timtapper.breren.com"
    assert publish.PAGES_HOSTS["gitlab"].site == publish.PAGES_HOSTS["codeberg"].site == publish.SITE
    assert publish.PAGES_HOSTS["gitlab"].ci_job and not publish.PAGES_HOSTS["codeberg"].ci_job


def test_the_command_reports_a_refusal_and_fails(monkeypatch, tmp_path):
    monkeypatch.setitem(publish.PAGES_HOSTS, "codeberg", publish.PagesHost(tmp_path / "nothing"))
    git = []
    monkeypatch.setattr(publish, "_git", lambda cwd, *args: git.append(args) or "")  # this runs in the real repository
    assert publish.main(["2.0.0", "--remote", "codeberg"]) == 1
    assert not any(args[0] == "push" for args in git)
