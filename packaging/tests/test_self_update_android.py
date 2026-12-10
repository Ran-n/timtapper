#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 22:45:06.969963
Revised: 2026/12/10 22:06:56.788837

The in-app updater end to end on Android, as a person meets it: a Timtapper 0.0.1 finds 0.0.2 on a release server,
downloads it, checks its `.minisig` and `.b3`, and hands it to Android's package installer; the person confirms
Update, and the app opens as 0.0.2 with its data.

Debug builds of the driven APK (`com.breren.timtapper.driven`, tests/rendered_rust/build_driven.py) compiled as 0.0.1
(version code 1) and 0.0.2 (version code 2) into `target/e2e`. An Android app gets no environment, so the updater's
test overrides are compiled in: the release target `android-x86_64`, the release server's address (the phone's
`127.0.0.1:47321`, forwarded to the host with `adb reverse`) and a key made for the run. Release builds ignore them.

Marker `rust_android` (never in a default run). The emulator is tests/rendered_rust/android_phone.py's (TIMTAPPER_AVD
names the AVD); the first run builds for several minutes."""

import re
import shutil
import sys
import time
from pathlib import Path

import pytest

from self_update_release import DEVICE_PORT, E2E, ReleaseServer, make_key, publish, sources

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests" / "rendered_rust"))

import build_driven  # noqa: E402
import rs_android  # noqa: E402

pytestmark = pytest.mark.rust_android

OLD, NEW = "0.0.1", "0.0.2"
TARGET = "android-x86_64"
INSTALL_TIMEOUT = 120  # seconds from Update to the new version installed


@pytest.fixture(scope="module")
def builds(tmp_path_factory) -> dict:
    """Both APKs, with the test overrides compiled in, and 0.0.2 published with `.b3` and `.minisig`."""
    folder = tmp_path_factory.mktemp("android-builds")
    secret = folder / "test-signing.key"
    key = make_key(secret, NEW)
    overrides = {
        "TIMTAPPER_RELEASE_TARGET": TARGET,
        "TIMTAPPER_UPDATE_SOURCES": sources(DEVICE_PORT),
        "TIMTAPPER_UPDATE_KEY": key,
    }
    apks = {}
    for code, version in [(2, NEW), (1, OLD)]:
        extra = {**overrides, "TIMTAPPER_TEST_VERSION": version}
        built = build_driven.build_android(E2E, (code, version), extra)
        apks[version] = shutil.copy2(built, folder / f"driven-{version}.apk")
    released = publish(Path(apks[NEW]), (TARGET, NEW), folder=folder / "release", secret=secret)
    return {"old": Path(apks[OLD]), "released": released}


@pytest.fixture
def playwright():
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        yield pw


def installed_version(phone) -> str:
    dump = phone.shell("dumpsys", "package", rs_android.PACKAGE)
    names = [line.split("=", 1)[1].strip() for line in dump.splitlines() if "versionName=" in line]
    return names[0] if names else ""


def confirm_install(app) -> None:
    """Taps Update in Android's installer; if it never asks, fails with what the phone and the app show instead."""
    try:
        app.phone.tap_on_screen("Update", timeout=60, exact=True)
    except Exception as error:
        dump = app.phone.run("exec-out", "uiautomator", "dump", "/dev/tty")
        labels = [t for t in re.findall(r'(?:text|content-desc)="([^"]+)"', dump) if t.strip()]
        banner = app.page.locator("[data-testid=update-banner]").all_inner_texts()
        alerts = app.page.locator("[role=alert]").all_inner_texts()
        raise AssertionError(f"no installer: on screen {labels}; banner {banner}; alerts {alerts}") from error


def until_installed(phone, version: str) -> None:
    """Waits for Android's installer to have put `version` in place."""
    deadline = time.monotonic() + INSTALL_TIMEOUT
    while installed_version(phone) != version:
        assert time.monotonic() < deadline, f"still {installed_version(phone)}"
        time.sleep(1)


def find_the_update(app) -> None:
    """Settings shows the old version, and checking finds the new one."""
    version = app.page.locator("[data-testid=update-version]")
    assert version.inner_text().strip() == f"Version {OLD}"
    app.tap("update-check")
    status = app.page.locator("[data-testid=update-status]")
    status.filter(has_text=f"Timtapper {NEW} is available").wait_for(timeout=30_000)


def test_the_app_updates_itself_through_androids_installer(builds, playwright, tmp_path, monkeypatch):
    monkeypatch.setattr(rs_android, "APK", builds["old"])
    server = ReleaseServer(builds["released"].parent, NEW, seen_port=DEVICE_PORT)
    app = rs_android.AndroidTarget(playwright, tmp_path)
    try:
        app.phone.run("reverse", f"tcp:{DEVICE_PORT}", f"tcp:{server.port}")
        # what the person grants on the first update: installing from this app
        app.phone.shell("appops", "set", rs_android.PACKAGE, "REQUEST_INSTALL_PACKAGES", "allow")
        newest = app.show("/settings")
        find_the_update(app)
        app.tap("update-install-settings")
        confirm_install(app)
        until_installed(app.phone, NEW)
        app.restart()  # the installer ended the old process
        app.go("/settings")
        assert app.page.locator("[data-testid=update-version]").inner_text().strip() == f"Version {NEW}"
        assert any(e["id"] == newest for e in app.state()["events"]), "the data came through the update"
        name = builds["released"].name
        for path in ["/github", f"/files/{name}.minisig", f"/files/{name}.b3", f"/files/{name}"]:
            assert server.requests.get(path) == 1, (path, server.requests)
    finally:
        app.phone.run("reverse", "--remove", f"tcp:{DEVICE_PORT}", check=False)
        app.quit()
        server.close()
