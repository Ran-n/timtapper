#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 22:35:11.763899
Revised: 2026/12/20 12:27:08.910364

The in-app updater end to end, as a person meets it: a Timtapper 0.0.1 finds 0.0.2 on a release server, downloads
it, checks its `.minisig` and `.b3`, puts it in place of itself and restarts into it; on Windows both as a portable
copy and as an installed one, whose installed-app record then says 0.0.2.

Debug builds of the driven app (self_update_release.py), which read the updater's test overrides
(`TIMTAPPER_RELEASE_TARGET`, `TIMTAPPER_UPDATE_SOURCES`, `TIMTAPPER_UPDATE_KEY`, `TIMTAPPER_UPDATE_DIR`); release
builds ignore them, so this is the whole path a release takes except the compiled-in keys and forges.

Marker `rust_windows` (never in a default run). The first run builds for several minutes; later ones reuse
`target/e2e`. Needs dx 0.7.10, and Inno Setup for the installed case (as packaging/windows/build-installer.py).
"""

import importlib
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from contextlib import ExitStack, contextmanager
from pathlib import Path

import pytest

from self_update_release import ReleaseServer, build_app, make_key, publish

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "packaging" / "windows"))
sys.path.insert(0, str(ROOT / "tests" / "rendered_rust"))

from rs_targets import BOOT_TIMEOUT, DriverError, Target, free_port  # noqa: E402
from rs_windows import remove_folder  # noqa: E402

installer_test = importlib.import_module("test-installer")

pytestmark = pytest.mark.rust_windows

OLD, NEW = "0.0.1", "0.0.2"
TARGET = "windows-x86_64"
UPDATE_TIMEOUT = 120  # seconds from "Update and restart" to the old process gone


@pytest.fixture(scope="module")
def builds(tmp_path_factory) -> dict:
    """Both versions of the app, and the new one published as its portable exe with `.b3` and `.minisig`."""
    folder = tmp_path_factory.mktemp("builds")
    new = build_app(NEW, folder / NEW)
    old = build_app(OLD, folder / OLD)
    key = make_key(folder / "test-signing.key", NEW)
    released = publish(new, (f"{TARGET}-portable", NEW), folder=folder / "release", secret=folder / "test-signing.key")
    return {"old": old.parent, "released": released, "key": key}


@pytest.fixture
def server(builds):
    release = ReleaseServer(builds["released"].parent, NEW, key=builds["key"])
    yield release
    release.close()


@pytest.fixture
def playwright():
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        yield pw


def public_scratch(name: str) -> Path:
    """A folder under %PUBLIC%, so no path the app shows or logs names the person running the test."""
    folder = Path(os.environ.get("PUBLIC", r"C:\Users\Public")) / f"timtapper-{name}-{os.getpid()}"
    remove_folder(folder)
    folder.mkdir(parents=True)
    return folder


def processes_in(folder: Path) -> list[int]:
    """The ids of the running processes whose program is inside `folder` (the restarted app isn't our child)."""
    script = (
        "Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -and "
        f"$_.ExecutablePath.StartsWith('{folder}', 'OrdinalIgnoreCase') }} | ForEach-Object {{ $_.ProcessId }}"
    )
    out = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True, check=True)
    return [int(line) for line in out.stdout.split()]


class UpdatingApp(Target):
    """The driven app run from `program` as a release build for Windows that asks `server` for updates. It follows
    the app across its own restart: the debugging port and the driver flag go with the environment."""

    name = "windows"

    def __init__(self, playwright, program: Path, server: ReleaseServer, scratch: Path) -> None:
        # fail closed: a debug build with a release target and no test sources would ask the real forges
        assert server.sources.startswith("http://127.0.0.1:"), server.sources
        self.playwright = playwright
        self.program = program
        self.port = free_port()
        env = dict(
            os.environ,
            TIMTAPPER_DATA_DIR=str(scratch / "data"),
            WEBVIEW2_USER_DATA_FOLDER=str(scratch / "webview"),
            WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f"--remote-debugging-port={self.port}",
            TIMTAPPER_SHOW_TEST_WINDOW="0",
            TIMTAPPER_RELEASE_TARGET=TARGET,
            TIMTAPPER_UPDATE_SOURCES=server.sources,
            TIMTAPPER_UPDATE_KEY=server.key,
            TIMTAPPER_UPDATE_DIR=str(scratch / "updates"),
        )
        self.log = open(scratch / "app.log", "w", encoding="utf-8")  # noqa: SIM115 - open for the app's life
        self.browser = None
        self.proc = subprocess.Popen([str(program)], env=env, stdout=self.log, stderr=subprocess.STDOUT)
        try:
            self.connect()
        except BaseException:  # the caller gets no object to quit, so a failed start ends the app here
            self.quit()
            raise

    def connect(self) -> None:
        """Playwright on the app's page. After a restart the old WebView can still answer on the port while it shuts
        down, then drop the connection: every failure before the deadline is tried again."""
        deadline = time.monotonic() + BOOT_TIMEOUT
        while True:
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{self.port}/json/version", timeout=1).close()
                self.browser = self.playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{self.port}")
                self.page = self.browser.contexts[0].pages[0]
                break
            except Exception as error:  # a port not open yet, or a WebView going away
                if time.monotonic() > deadline:
                    raise DriverError(f"the app's WebView never took a connection ({error})") from None
                time.sleep(0.5)
        self.wait_ready()

    def follow_restart(self) -> None:
        """Waits for the first process to end (it exits once it has started the update), then for the new one."""
        self.proc.wait(UPDATE_TIMEOUT)
        self.browser.close()
        self.browser = None
        self.connect()
        assert processes_in(self.program.parent), "the update runs from the same program"

    def quit(self) -> None:
        """Ends the app this object started (and any process still running from its folder), then closes its log."""
        with ExitStack() as undo:
            undo.callback(self.log.close)
            undo.callback(self._end_app)
            if self.browser is not None:
                self.browser.close()

    def _end_app(self) -> None:
        if self.proc.poll() is None:
            subprocess.run(["taskkill", "/PID", str(self.proc.pid), "/T", "/F"], capture_output=True, check=False)
        for pid in processes_in(self.program.parent):
            subprocess.run(["taskkill", "/PID", str(pid), "/T", "/F"], capture_output=True, check=False)


def update_through_settings(app: UpdatingApp) -> None:
    """What a person does: Settings › Updates, Check now, then Update and restart."""
    app.show("/settings")
    assert app.page.locator("[data-testid=update-version]").inner_text().strip() == f"Version {OLD}"
    app.tap("update-check")
    status = app.page.locator("[data-testid=update-status]")
    status.filter(has_text=f"Timtapper {NEW} is available").wait_for(timeout=30_000)
    app.tap("update-install-settings")
    app.follow_restart()
    app.show("/settings")
    assert app.page.locator("[data-testid=update-version]").inner_text().strip() == f"Version {NEW}"


@contextmanager
def running_updater(playwright, program: Path, server: ReleaseServer, scratch: Path):
    """The updating app, ended when the block is left. A start that fails ends the app in UpdatingApp itself."""
    app = UpdatingApp(playwright, program, server, scratch)
    try:
        yield app
    finally:
        app.quit()


def check_replaced(program: Path, builds: dict, server: ReleaseServer) -> None:
    """The program is the downloaded release file, asked for once with its proofs before it."""
    printed = subprocess.run([program, "--version"], capture_output=True, text=True, check=True).stdout.strip()
    assert printed == f"Timtapper {NEW}", printed
    assert program.read_bytes() == builds["released"].read_bytes()
    name = builds["released"].name
    for path in ["/github", f"/files/{name}.minisig", f"/files/{name}.b3", f"/files/{name}"]:
        assert server.requests.get(path) == 1, (path, server.requests)


def test_a_portable_copy_updates_itself_and_restarts(builds, server, playwright):
    scratch = public_scratch("self-update")
    try:
        shutil.copytree(builds["old"], scratch / "Timtapper")
        program = scratch / "Timtapper" / "timtapper.exe"
        with running_updater(playwright, program, server, scratch) as app:
            update_through_settings(app)
        check_replaced(program, builds, server)
    finally:
        remove_folder(scratch)


def build_old_installer(builds: dict, out: Path) -> Path:
    command = [sys.executable, str(ROOT / "packaging" / "windows" / "build-installer.py")]
    options = ["--version", OLD, "--exe", str(builds["old"] / "timtapper.exe"), "--out", str(out), "--unsigned"]
    subprocess.run([*command, *options], check=True)
    return out / f"timtapper-{OLD}-{TARGET}-setup.exe"


def wait_record(version: str) -> dict:
    """The installed-app record once it names `version` (the new version corrects it at its start)."""
    deadline = time.monotonic() + 30
    while (record := installer_test.record() or {}).get("DisplayVersion") != version:
        if time.monotonic() > deadline:
            raise AssertionError(f"the installed-app record still says {record}")
        time.sleep(0.5)
    return record


def test_an_installed_copy_updates_itself_and_its_record(builds, server, playwright, tmp_path):
    installer_test.refuse_beside_a_real_install()
    setup = build_old_installer(builds, tmp_path)
    target = installer_test.SCRATCH / "Timtapper"
    scratch = public_scratch("self-update-installed")
    try:
        shutil.rmtree(installer_test.SCRATCH, ignore_errors=True)
        installer_test.install(setup, target)
        wait_record(OLD)
        # a debug build reads its stylesheets from the folder beside it; the installer carries only the program
        shutil.copytree(builds["old"] / "assets", target / "assets")
        program = target / "timtapper.exe"
        with running_updater(playwright, program, server, scratch) as app:
            update_through_settings(app)
            wait_record(NEW)
        check_replaced(program, builds, server)
        shutil.rmtree(target / "assets")
        installer_test.uninstall(target)
    finally:
        installer_test.clean_up()
        remove_folder(scratch)
