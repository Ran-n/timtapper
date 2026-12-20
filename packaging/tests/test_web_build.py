#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 23:38:26.744747
Revised: 2026/12/20 12:27:08.941112

packaging/web/build.py without dx: the page's additions (version, icons, wasm preload, worker registration), the
worker's list of the build's files and its id, the brotli and gzip copies, and the zip.
"""

import gzip
import importlib.util
import json
import re
import shutil
import subprocess
import zipfile
from pathlib import Path

import pytest
from PIL import Image

# loaded under its own name: test_android_build.py imports packaging/android/build.py as `build`
_SPEC = importlib.util.spec_from_file_location("web_build", Path(__file__).resolve().parents[1] / "web" / "build.py")
build = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(build)
import app_icon  # noqa: E402  packaging/, which build.py puts on the path

PAGE = """<!DOCTYPE html>
<html>
    <head>
    <link rel="preload" as="script" href="/timtapper/assets/timtapper-dxh1.js" crossorigin></head>
    <body>
        <div id="main"></div>
    <script type="module" async src="/timtapper/assets/timtapper-dxh1.js"></script>
    </body>
</html>
"""


@pytest.fixture
def site(tmp_path) -> Path:
    """A site as dx leaves it: the page, the script, the wasm and a stylesheet."""
    root = tmp_path / "public"
    (root / "assets").mkdir(parents=True)
    (root / "index.html").write_text(PAGE, encoding="utf-8")
    (root / "assets" / "timtapper-dxh1.js").write_text("export default 1;", encoding="utf-8")
    (root / "assets" / "timtapper_bg-dxh2.wasm").write_bytes(b"\0asm" + bytes(200))
    (root / "assets" / "shared-dxh3.css").write_text("body{}" * 50, encoding="utf-8")
    return root


def worker_build(site: Path) -> dict:
    first = (site / "sw.js").read_text(encoding="utf-8").splitlines()[0]
    return json.loads(first.removeprefix("const BUILD = ").removesuffix(";"))


def test_the_page_says_its_version_preloads_the_wasm_and_registers_the_worker(site):
    build.add_worker(site, "1.6.0")
    page = (site / "index.html").read_text(encoding="utf-8")
    assert '<meta name="timtapper-version" content="1.6.0">' in page
    assert 'rel="preload" as="fetch" type="application/wasm" href="/timtapper/assets/timtapper_bg-dxh2.wasm"' in page
    assert '<script data-sw="/timtapper/sw.js">' in page and "serviceWorker" in page
    assert page.index("timtapper-version") < page.index("</head>") < page.index("data-sw") < page.index("</body>")


def test_the_worker_keeps_every_file_of_the_build_and_the_page_as_the_folder(site):
    build.add_worker(site, "1.6.0")
    manifest = worker_build(site)
    assert manifest["files"] == [
        "./",
        "apple-touch-icon.png",
        "assets/shared-dxh3.css",
        "assets/timtapper-dxh1.js",
        "assets/timtapper_bg-dxh2.wasm",
        "favicon.ico",
    ]
    assert "self.addEventListener" in (site / "sw.js").read_text(encoding="utf-8")


def test_the_page_names_the_apps_icon_for_the_tab_and_the_home_screen(site):
    build.add_worker(site, "1.6.0")
    page = (site / "index.html").read_text(encoding="utf-8")
    assert '<link rel="icon" href="/timtapper/favicon.ico" sizes="any">' in page
    assert '<link rel="apple-touch-icon" href="/timtapper/apple-touch-icon.png">' in page
    assert (site / "favicon.ico").read_bytes() == app_icon.FAVICON.read_bytes()
    with Image.open(site / "apple-touch-icon.png") as touch:
        assert touch.size == (180, 180) and touch.mode == "RGB"  # iOS fills transparency with black
    build.add_worker(site, "1.6.0", "/")
    assert '<link rel="icon" href="/favicon.ico" sizes="any">' in (site / "index.html").read_text(encoding="utf-8")


def without_comments(text: str) -> str:
    """The text with HTML, CSS and Rust comments taken out: a comment that names a rule doesn't put the rule in."""
    text = re.sub(r"<!--.*?-->|/\*.*?\*/", "", text, flags=re.S)
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))


def test_the_page_stays_hidden_until_its_stylesheet_is_in(site):
    """The unstyled first frame (plain black text, bare buttons) was seen before shared.css loaded."""
    build.add_worker(site, "1.6.0")
    page = (site / "index.html").read_text(encoding="utf-8")
    assert f"<style>{build.HIDE_UNTIL_STYLED}</style>" in page
    assert page.index(build.HIDE_UNTIL_STYLED) < page.index("</head>")
    root = Path(__file__).resolve().parents[2]
    launch = without_comments((root / "crates/app/timtapper/src/launch.rs").read_text(encoding="utf-8"))
    assert f"<style>{build.HIDE_UNTIL_STYLED}</style>" in launch
    shared = without_comments((root / "crates/ui/shared/assets/shared.css").read_text(encoding="utf-8"))
    assert "body { visibility: visible; }" in shared  # what shows it


def test_the_page_is_also_the_404_page_so_a_link_to_a_screen_opens_the_app(site):
    build.add_worker(site, "1.6.0")
    assert (site / "404.html").read_bytes() == (site / "index.html").read_bytes()
    assert "404.html" not in worker_build(site)["files"]


def test_the_root_copy_loads_and_registers_from_the_domain_root(site):
    build.add_worker(site, "1.6.0", "/")
    page = (site / "index.html").read_text(encoding="utf-8")
    assert 'type="application/wasm" href="/assets/timtapper_bg-dxh2.wasm"' in page
    assert '<script data-sw="/sw.js">' in page


def test_each_base_has_its_own_site_folder_and_dx_gets_it_as_its_base_path(monkeypatch):
    assert build.SITES[build.BASE] == build.SITE
    assert build.SITES["/"] != build.SITE
    calls = []
    monkeypatch.setattr(build.subprocess, "run", lambda args, **kw: calls.append(args))
    monkeypatch.setattr(build, "OUTPUT", Path("no-such-output"))
    build.build({}, "/timtapper/")
    build.build({}, "/")
    assert calls[0][-2:] == ["--base-path", "timtapper"]
    assert calls[1][-2:] == ["--base-path", "/"]


def test_another_build_is_another_cache(site, tmp_path):
    other = tmp_path / "other"
    shutil.copytree(site, other)
    build.add_worker(site, "1.6.0")
    build.add_worker(other, "1.6.1")  # only the page's version differs
    assert worker_build(site)["id"] != worker_build(other)["id"]


def test_the_same_files_are_the_same_build(site, tmp_path):
    files = build.site_files(site)
    assert build.build_id(site, files) == build.build_id(site, files)


def test_a_page_dx_changed_is_refused(site):
    (site / "index.html").write_text("<html><body></body></html>", encoding="utf-8")
    with pytest.raises(SystemExit, match="dx changed its page"):
        build.add_worker(site, "1.6.0")


@pytest.mark.skipif(shutil.which("node") is None, reason="the brotli copies need Node")
def test_every_file_that_compresses_gets_brotli_and_gzip_copies_that_unpack_to_it(site):
    (site / "assets" / "logo.png").write_bytes(b"png")
    compressed = build.compress(site)
    assert sorted(p.name for p in compressed) == [
        "index.html",
        "shared-dxh3.css",
        "timtapper-dxh1.js",
        "timtapper_bg-dxh2.wasm",
    ]
    for file in compressed:
        assert gzip.decompress(file.with_name(file.name + ".gz").read_bytes()) == file.read_bytes()
        unpacked = subprocess.run(
            ["node", "-e", "process.stdout.write(require('zlib').brotliDecompressSync(require('fs').readFileSync(0)))"],
            input=file.with_name(file.name + ".br").read_bytes(),
            capture_output=True,
            check=True,
        ).stdout
        assert unpacked == file.read_bytes(), file.name
    assert not (site / "assets" / "logo.png.br").exists(), "a PNG is compressed already"


def test_the_zip_holds_the_site_in_a_fixed_order_with_fixed_times(site, tmp_path):
    first = build.zip_site(site, tmp_path / "a", "1.6.0")
    second = build.zip_site(site, tmp_path / "b", "1.6.0")
    assert first.name == "timtapper-1.6.0-web.zip"
    assert first.read_bytes() == second.read_bytes(), "the same site makes the same zip"
    with zipfile.ZipFile(first) as zipped:
        assert zipped.namelist() == build.site_files(site)
        assert {i.date_time for i in zipped.infolist()} == {(1980, 1, 1, 0, 0, 0)}


@pytest.mark.regression
@pytest.mark.parametrize("flag", ["--site-only", "--root"])
def test_building_the_site_to_publish_leaves_the_release_files_alone(site, tmp_path, monkeypatch, flag):
    """Building the site for publish.py also wrote dist/'s web zip, over the one CI built and attested."""
    dist = tmp_path / "dist"
    dist.mkdir()
    released = dist / "timtapper-1.6.0-web.zip"
    released.write_bytes(b"CI's zip")
    staged = []
    monkeypatch.setattr(build, "wasm_compiler", lambda env: env)
    monkeypatch.setattr(build, "build", lambda env, base: site)
    monkeypatch.setattr(build, "stage", lambda public, version, base: staged.append(base) or public)
    monkeypatch.setattr("sys.argv", ["build.py", "--version", "1.6.0", "--out", str(dist), flag])
    build.main()
    assert staged == ["/" if flag == "--root" else build.BASE]
    assert released.read_bytes() == b"CI's zip" and [f.name for f in dist.iterdir()] == [released.name]
