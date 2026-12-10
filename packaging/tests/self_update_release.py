#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 22:35:11.793751
Revised: 2026/12/10 22:06:56.558980

The two halves of a release for the end-to-end update test (test_self_update.py): the app built as an old and a new
version, and a local release server that publishes the new one as GitHub and GitLab would.

The apps are debug builds of the driven app (feature `test-driver`), compiled as each version through
`TIMTAPPER_TEST_VERSION` into their own target folder (`target/e2e`), so the rendered suite's builds are never
touched. The release is signed with a key made for the run, never the real release key, and named by the app's own
`timtapper-asset-name`.
"""

import json
import os
import shutil
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "packaging"))

import release_files  # noqa: E402

DEVICE_PORT = 47321  # where a phone reaches the release server (`adb reverse`): an Android build has it compiled in

E2E = ROOT / "target" / "e2e"
APP = ROOT / "crates" / "app" / "timtapper"


def sources(port: int) -> str:
    """TIMTAPPER_UPDATE_SOURCES for a release server on `port`."""
    return f"http://127.0.0.1:{port}/github|http://127.0.0.1:{port}/gitlab"


def e2e_env(version: str) -> dict:
    """The environment that builds into target/e2e as `version`."""
    return dict(os.environ, CARGO_TARGET_DIR=str(E2E), TIMTAPPER_TEST_VERSION=version)


def build_app(version: str, into: Path) -> Path:
    """The driven Windows app compiled as `version`, copied (program and assets) to `into`; returns the program."""
    command = ["dx", "build", "--platform", "desktop", "--features", "test-driver"]
    subprocess.run(command, cwd=APP, env=e2e_env(version), check=True)
    shutil.copytree(E2E / "dx" / "timtapper" / "debug" / "windows" / "app", into)
    program = into / "timtapper.exe"
    printed = subprocess.run([program, "--version"], capture_output=True, text=True, check=True).stdout.strip()
    assert printed == f"Timtapper {version}", printed
    return program


def tool(package: str, version: str, binary: str = "") -> Path:
    """The program `binary` (else the package's own) of a workspace package compiled as `version`
    (timtapper-sign signs as the version it was built as)."""
    subprocess.run(["cargo", "build", "-q", "-p", package], cwd=ROOT, env=e2e_env(version), check=True)
    return E2E / "debug" / f"{binary or package}.exe"


def asset_name(asset: str, version: str) -> str:
    """The release file's name, from the app's own naming function."""
    printed = subprocess.run(
        [tool("timtapper-updater", version, "timtapper-asset-name"), asset],
        capture_output=True,
        text=True,
        check=True,
    )
    return printed.stdout.strip()


def make_key(secret: Path, version: str) -> str:
    """A signing key made for this run (by timtapper-sign built as `version`, the one that signs after), its secret
    half in `secret`; returns the public half in hex (the form TIMTAPPER_UPDATE_KEY takes)."""
    printed = subprocess.run([tool("timtapper-sign", version), "keygen", secret], capture_output=True, text=True)
    if printed.returncode != 0:
        raise RuntimeError(f"timtapper-sign keygen: {printed.stderr.strip()}")
    return printed.stdout.split()[0]


def publish(program: Path, release: tuple[str, str], *, folder: Path, secret: Path) -> Path:
    """`program` as the release file `release` (its asset key and version) in `folder`, with its `.b3`, and its
    `.minisig` signed with `secret`, which is deleted after; returns the file."""
    asset, version = release
    folder.mkdir(parents=True, exist_ok=True)
    released = folder / asset_name(asset, version)
    shutil.copy2(program, released)
    release_files.write_checksum(released)
    try:
        subprocess.run([tool("timtapper-sign", version), "sign", secret, released], check=True)
    finally:
        secret.unlink()
    return released


class ReleaseServer:
    """GitHub's "latest release" answer for `version` with every file in `release`, and the files; GitLab answers
    503, so a check also shows GitHub alone is enough. Counts every request by path. Its links name `seen_port`
    when the app reaches it through a forwarded port (`adb reverse` on a phone), else its own."""

    def __init__(self, release: Path, version: str, *, seen_port: int = 0, key: str = "") -> None:
        self.release = release
        self.version = version
        self.key = key  # the release's public key, which the app is told to trust
        self.requests: dict[str, int] = {}
        self.httpd = ThreadingHTTPServer(("127.0.0.1", 0), _handler(self))
        self.port = self.httpd.server_address[1]
        self.base = f"http://127.0.0.1:{seen_port or self.port}"
        self.thread = threading.Thread(target=self.httpd.serve_forever, name="release-server", daemon=True)
        self.thread.start()

    @property
    def sources(self) -> str:
        """TIMTAPPER_UPDATE_SOURCES for this server."""
        return sources(self.port)

    def latest(self) -> bytes:
        assets = [
            {"name": f.name, "browser_download_url": f"{self.base}/files/{f.name}", "size": f.stat().st_size}
            for f in sorted(self.release.iterdir())
        ]
        answer = {
            "tag_name": f"v{self.version}",
            "name": f"Timtapper {self.version}",
            "html_url": f"{self.base}/page",
            "draft": False,
            "prerelease": False,
            "assets": assets,
        }
        return json.dumps(answer).encode()

    def answer(self, path: str) -> tuple[int, bytes, str]:
        self.requests[path] = self.requests.get(path, 0) + 1
        if path == "/github":
            return 200, self.latest(), "application/json"
        file = self.release / path.removeprefix("/files/")
        if path.startswith("/files/") and file.is_file():
            return 200, file.read_bytes(), "application/octet-stream"
        return 503, b"down for the test", "text/plain"

    def close(self) -> None:
        self.httpd.shutdown()
        self.httpd.server_close()
        self.thread.join(5)


def _handler(server: ReleaseServer) -> type[BaseHTTPRequestHandler]:
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:  # http.server's name
            code, body, kind = server.answer(self.path)
            self.send_response(code)
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args) -> None:  # the counts say what was asked
            pass

    return Handler
