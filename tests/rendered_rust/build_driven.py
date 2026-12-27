#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/05 22:51:40.663675
Revised: 2026/12/27 06:08:13.092122

Build the driven apps the rendered tests run (feature `test-driver`, debug): the Windows app, the web build and the
x86_64 Android APK. The APK is renamed `com.breren.timtapper.driven`, its own package with its own data, so the
driver never runs on a person's real app, and it never replaces the installed release.

Usage: uv run python tests/rendered_rust/build_driven.py [windows] [web] [android]   (default: all three)
Needs dx (dioxus-cli 0.7.10); the web build the NDK's clang for wasm32 C code; the APK the Android SDK and NDK
(ANDROID_HOME, ANDROID_NDK_HOME, else ~/Android/sdk and its newest NDK). TIMTAPPER_DRIVEN_TARGET builds the APK for
another Rust target, e.g. `armv7-linux-androideabi` for a 32-bit ARM phone (an Android 11 emulator image runs it).
"""

import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "packaging" / "android"))
from activity import clear_the_way, install_activity  # found through the path above
from signing import newest_ndk, sdk  # as the linker wrapper: a Python too old for it fails here, not after the compile

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "crates" / "app" / "timtapper"
RELEASE_ID = 'applicationId = "com.breren.timtapper"'
DRIVEN_ID = 'applicationId = "com.breren.timtapper.driven"'


def ndk() -> Path:
    if os.environ.get("ANDROID_NDK_HOME"):
        return Path(os.environ["ANDROID_NDK_HOME"])
    return newest_ndk()


def llvm_bin() -> Path:
    return ndk() / "toolchains" / "llvm" / "prebuilt" / "windows-x86_64" / "bin"


def dx(platform: str, *extra: str, env: dict | None = None) -> None:
    command = ["dx", "build", "--platform", platform, "--features", "test-driver", *extra]
    print("+", " ".join(command), flush=True)
    subprocess.run(command, cwd=APP, check=True, env=env)


def build_windows() -> None:
    dx("desktop")


def build_web() -> None:
    env = dict(
        os.environ,
        CC_wasm32_unknown_unknown=str(llvm_bin() / "clang.exe"),
        AR_wasm32_unknown_unknown=str(llvm_bin() / "llvm-ar.exe"),
    )
    dx("web", env=env)


def build_android(
    target: Path = ROOT / "target", version: tuple[int, str] | None = None, extra: dict | None = None
) -> Path:
    """The driven APK, built into the cargo target folder `target`; `version` (version code, name) replaces dx's
    `1` and the workspace version, and `extra` adds build-time settings (the end-to-end update test's). Returns it."""
    env = dict(os.environ, ANDROID_HOME=str(sdk()), ANDROID_NDK_HOME=str(ndk()), CARGO_TARGET_DIR=str(target))
    env.update(extra or {})
    gradle = target / "dx" / "timtapper" / "debug" / "android" / "app"
    clear_the_way(gradle)
    dx("android", "--target", os.environ.get("TIMTAPPER_DRIVEN_TARGET", "x86_64-linux-android"), env=env)
    script = gradle / "app" / "build.gradle.kts"
    text = script.read_text(encoding="utf-8")
    if RELEASE_ID not in text and DRIVEN_ID not in text:
        raise SystemExit(f"{script}: no applicationId to rename (dx changed its Gradle project)")
    text = text.replace(RELEASE_ID, DRIVEN_ID)
    if version is not None:
        text = re.sub(r"versionCode = \d+", f"versionCode = {version[0]}", text)
        text = re.sub(r'versionName = "[^"]*"', f'versionName = "{version[1]}"', text)
    script.write_text(text, encoding="utf-8")
    install_activity(gradle)
    gradlew = gradle / ("gradlew.bat" if os.name == "nt" else "gradlew")
    print("+ gradlew assembleDebug (as com.breren.timtapper.driven)", flush=True)
    try:
        subprocess.run([str(gradlew), "assembleDebug", "--quiet"], cwd=gradle, check=True, env=env)
    finally:
        subprocess.run([str(gradlew), "--stop", "--quiet"], cwd=gradle, check=False, env=env)  # no daemon left
    return gradle / "app" / "build" / "outputs" / "apk" / "debug" / "app-debug.apk"


def main() -> None:
    builders = {"windows": build_windows, "web": build_web, "android": build_android}
    for name in sys.argv[1:] or list(builders):
        builders[name]()


if __name__ == "__main__":
    main()
