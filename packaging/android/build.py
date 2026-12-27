#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:30:05.296947
Revised: 2026/12/27 06:08:12.857230

Build every Android release artifact in one command: an APK per ABI, the universal APK and the AAB, each signed
with the upload key, scanned for build-machine paths, and given a BLAKE3 checksum and a release signature.

dx 0.7.10 builds one ABI at a time into one Gradle project, writes `versionCode = 1` and signs nothing. So this
runs dx once per ABI (with packaging/release_env.py's path remaps) and keeps each `libmain.so`, then puts the
app's own Android parts in (activity.py) and runs Gradle once per artifact with the ABIs and version code it
needs. Version codes follow the Python app's Android build: major, minor and patch two digits each,
times 10 000, plus the ABI's offset, so every artifact installs over the Python app and keeps its data. The universal
APK, the one the README recommends, has the highest offset: Android refuses a lower code than the installed one, so it
also installs over any ABI's APK of the same version (uninstalling to get past a refusal would delete the events). The
AAB has none.

The AAB is for Google Play, which forbids an app to update itself: its libraries are built apart, for the target
`android-aab` (no updater, crates/platform/updater/src/target.rs), and its manifest doesn't ask to install apps. Each
file is checked for that before it is signed.

Usage: python packaging/android/build.py [version] [--unsigned]   (default: the workspace version)
Writes dist/timtapper-<version>-<abi>.apk, -universal.apk and .aab, each with its .b3 and .minisig (release_files.py;
--unsigned leaves the .minisig out, for a local test build).
Signing: the upload key (signing.py says where it lives).
"""

import logging
import os
import re
import shutil
import subprocess
import sys
import tomllib
import zipfile
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import release_env  # packaging/, found through the path above
import webview_floor
from activity import MANIFEST, PERMISSION, allow_installs, clear_the_way, forbid_installs, install_activity
from release_files import finish
from signing import UploadKey, newest_ndk, sdk, sign_apk, sign_bundle

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "crates" / "app" / "timtapper"
GRADLE_PROJECT = ROOT / "target" / "dx" / "timtapper" / "release" / "android" / "app"
JNI_LIBS = GRADLE_PROJECT / "app" / "src" / "main" / "jniLibs"
ASSETS = GRADLE_PROJECT / "app" / "src" / "main" / "assets"
STAGE = ROOT / "target" / "android-release"
DIST = ROOT / "dist"
TRIPLES = {
    "arm64-v8a": "aarch64-linux-android",
    "armeabi-v7a": "armv7-linux-androideabi",
    "x86_64": "x86_64-linux-android",
}
APK, PLAY = "apk", "play"  # the two builds of the libraries: the APKs', and the Google Play bundle's
LINK_API = 28  # the API level the libraries are linked for, as in the link-*.cmd wrappers
# the ABIs' as Flutter's --split-per-abi adds them, the universal APK above them all
OFFSET = {"armeabi-v7a": 1000, "arm64-v8a": 2000, "x86_64": 4000, "universal": 5000}
ABI_ROOM = 10_000
_log = logging.getLogger("packaging.android.build")


@dataclass(frozen=True)
class Artifact:
    """One release file: the ABIs it carries, and how Gradle makes it."""

    label: str  # an ABI, "universal" or "bundle"
    abis: tuple[str, ...]
    task: str  # assembleRelease or bundleRelease

    def name(self, version: str) -> str:
        if self.label == "bundle":
            return f"timtapper-{version}.aab"
        return f"timtapper-{version}-{self.label}.apk"

    def version_code(self, version: str) -> int:
        return version_code(version, self.label)

    @property
    def stage(self) -> Path:
        """Where the libraries it carries are kept: the bundle's have no updater."""
        return STAGE / (PLAY if self.label == "bundle" else APK)


ARTIFACTS = (
    *(Artifact(abi, (abi,), "assembleRelease") for abi in TRIPLES),
    Artifact("universal", tuple(TRIPLES), "assembleRelease"),
    Artifact("bundle", tuple(TRIPLES), "bundleRelease"),
)


def version_code(version: str, label: str) -> int:
    """1.5.0 on arm64-v8a -> 105002000; the bundle gets no offset."""
    match = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", version)
    if not match:
        raise SystemExit(f"version {version}: expected MAJOR.MINOR.PATCH")
    major, minor, patch = map(int, match.groups())
    if minor > 99 or patch > 99:
        raise SystemExit(f"version {version}: minor and patch must stay below 100")
    return (major * 10_000 + minor * 100 + patch) * ABI_ROOM + OFFSET.get(label, 0)


def workspace_version() -> str:
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    return workspace["workspace"]["package"]["version"]


def ndk() -> Path:
    if os.environ.get("ANDROID_NDK_HOME"):
        return Path(os.environ["ANDROID_NDK_HOME"])
    return newest_ndk()


def build_env() -> dict[str, str]:
    env = {**os.environ, "ANDROID_HOME": str(sdk()), "ANDROID_NDK_HOME": str(ndk())}
    if os.name != "nt":
        env.update(unix_linkers(ndk()))
    return release_env.release_env(env)


def unix_linkers(ndk_root: Path) -> dict[str, str]:
    """Cargo's settings that name the NDK's own linkers, for a build off Windows: `.cargo/config.toml` names wrappers
    that only Windows runs."""
    found = sorted((ndk_root / "toolchains" / "llvm" / "prebuilt").glob("*/bin"))
    if not found:
        raise SystemExit(f"{ndk_root}: no toolchains/llvm/prebuilt/<host>/bin, so no linker")
    return {
        f"CARGO_TARGET_{triple.upper().replace('-', '_')}_LINKER": str(
            found[0] / f"{triple.replace('armv7-', 'armv7a-')}{LINK_API}-clang"
        )
        for triple in TRIPLES.values()
    }


def build_libraries(env: dict[str, str]) -> None:
    """dx's release build for each ABI, for the APKs (`TIMTAPPER_RELEASE_TARGET` names the ABI, so its updater fetches
    this ABI's APK) and for the Google Play bundle (`android-aab`: no updater), each `libmain.so` kept in STAGE (the
    next dx build rewrites the project). The project's assets are emptied first: dx adds each build's hashed files
    beside the last's, so old stylesheets and fonts would ship too."""
    shutil.rmtree(STAGE, ignore_errors=True)
    shutil.rmtree(ASSETS, ignore_errors=True)
    clear_the_way(GRADLE_PROJECT)
    for abi, triple in TRIPLES.items():
        command = ["dx", "build", "--platform", "android", "--release", "--target", triple]
        _log.info("+ %s", " ".join(command))
        for kind, target in ((APK, f"android-{abi}"), (PLAY, "android-aab")):
            subprocess.run(command, cwd=APP, check=True, env={**env, "TIMTAPPER_RELEASE_TARGET": target})
            stage(abi, STAGE / kind)


def stage(abi: str, folder: Path) -> None:
    """The library dx just built for `abi`, kept in `folder` without the workspace's path."""
    built = JNI_LIBS / abi / "libmain.so"
    if not built.exists():
        raise SystemExit(f"{built} is missing: dx changed where it puts the library")
    (folder / abi).mkdir(parents=True)
    shutil.copy2(built, folder / abi / "libmain.so")
    release_env.scrub(folder / abi / "libmain.so")


def use_abis(abis: Iterable[str], folder: Path) -> None:
    """The Gradle project's jniLibs holding exactly `abis`, from `folder`."""
    shutil.rmtree(JNI_LIBS, ignore_errors=True)
    for abi in abis:
        shutil.copytree(folder / abi, JNI_LIBS / abi)


def set_version(code: int, version: str) -> None:
    gradle = GRADLE_PROJECT / "app" / "build.gradle.kts"
    text = gradle.read_text(encoding="utf-8")
    text = re.sub(r"versionCode = \d+", f"versionCode = {code}", text)
    text = re.sub(r'versionName = "[^"]*"', f'versionName = "{version}"', text)
    gradle.write_text(text, encoding="utf-8")


def gradlew() -> list[str]:
    """The project's Gradle wrapper; off Windows through `sh`: dx writes it without the execute permission."""
    if os.name == "nt":
        return [str(GRADLE_PROJECT / "gradlew.bat")]
    return ["sh", str(GRADLE_PROJECT / "gradlew")]


def gradle(task: str, env: dict[str, str]) -> Path:
    """Runs `task` and returns the unsigned artifact it made."""
    outputs = GRADLE_PROJECT / "app" / "build" / "outputs"
    shutil.rmtree(outputs, ignore_errors=True)
    subprocess.run([*gradlew(), task, "--quiet"], cwd=GRADLE_PROJECT, check=True, env=env)
    pattern = "bundle/release/*.aab" if task == "bundleRelease" else "apk/release/*.apk"
    found = sorted(outputs.glob(pattern))
    if len(found) != 1:
        raise SystemExit(f"gradle {task} made {[p.name for p in found]}, expected one file")
    return found[0]


def asks_to_install(built: Path) -> bool:
    """Whether the merged manifest in `built` asks to install apps: an APK's is binary XML (its texts UTF-8 or
    UTF-16), a bundle's a protocol buffer (UTF-8)."""
    name = PERMISSION.split('"')[1]
    with zipfile.ZipFile(built) as archive:
        (path,) = (n for n in archive.namelist() if n in {"AndroidManifest.xml", "base/manifest/AndroidManifest.xml"})
        manifest = archive.read(path)
    return name.encode() in manifest or name.encode("utf-16-le") in manifest


def make(artifact: Artifact, version: str, env: dict[str, str], *, key: UploadKey) -> Path:
    use_abis(artifact.abis, artifact.stage)
    installs = artifact.label != "bundle"
    (allow_installs if installs else forbid_installs)(GRADLE_PROJECT / MANIFEST)
    code = artifact.version_code(version)
    set_version(code, version)
    unsigned = gradle(artifact.task, env)
    release_env.check(unsigned)  # before it is signed: a leaked path never gets a signature
    if asks_to_install(unsigned) != installs:
        raise SystemExit(f"{unsigned}: {'no' if installs else 'has the'} permission to install apps")
    webview_floor.check(unsigned)  # Android 11's WebView drops a CSS rule it doesn't know
    out = DIST / artifact.name(version)
    (sign_bundle if artifact.task == "bundleRelease" else sign_apk)(unsigned, out, key)
    _log.info("%s (versionCode %d)", out, code)
    return out


def main(argv: list[str]) -> None:
    signed = "--unsigned" not in argv
    argv = [a for a in argv if a != "--unsigned"]
    version = argv[0] if argv else workspace_version()
    key = UploadKey.load()
    env = build_env()
    DIST.mkdir(exist_ok=True)
    try:
        build_libraries(env)
        install_activity(GRADLE_PROJECT)
        made = [make(artifact, version, env, key=key) for artifact in ARTIFACTS]
    finally:
        stop_gradle(env)
        shutil.rmtree(STAGE, ignore_errors=True)  # a failed build leaves no half-filled stage behind
    finish(made, signed)


def stop_gradle(env: dict[str, str]) -> None:
    """Stops the Gradle daemon, if the project was made (a build that failed before dx has no project to stop)."""
    command = gradlew()
    if Path(command[-1]).exists():
        subprocess.run([*command, "--stop", "--quiet"], cwd=GRADLE_PROJECT, check=False, env=env)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(name)s: %(message)s")
    main(sys.argv[1:])
