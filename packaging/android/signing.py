#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:30:05.334551
Revised: 2026/12/20 02:44:18.402383

Signing Android release artifacts with the upload key, the one the Python app's releases carry, so an update
installs over them.

The key: ../secrets/timtapper-upload.jks, alias "upload", password in ../secrets/timtapper-upload.pass
(TIMTAPPER_KEYSTORE, TIMTAPPER_KEY_ALIAS and TIMTAPPER_KEY_PASSWORD override them). The password reaches the
signers through the environment, never the command line.
"""

import os
import shutil
import subprocess
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UPLOAD_KEY_FOLDER = ROOT.parent / "secrets"


def sdk() -> Path:
    return Path(os.environ.get("ANDROID_HOME") or Path.home() / "Android" / "sdk")


@dataclass(frozen=True)
class UploadKey:
    store: str
    alias: str
    password: str

    @classmethod
    def load(cls) -> UploadKey:
        password = os.environ.get("TIMTAPPER_KEY_PASSWORD")
        if not password:
            password = (UPLOAD_KEY_FOLDER / "timtapper-upload.pass").read_text(encoding="utf-8").strip()
        return cls(
            os.environ.get("TIMTAPPER_KEYSTORE", str(UPLOAD_KEY_FOLDER / "timtapper-upload.jks")),
            os.environ.get("TIMTAPPER_KEY_ALIAS", "upload"),
            password,
        )


def build_tools() -> Path:
    """The newest build-tools folder, by version number (as text, 9.0.0 would beat 35.0.0)."""
    folders = [p for p in (sdk() / "build-tools").iterdir() if p.is_dir()]
    return max(folders, key=lambda p: tuple(int(n) if n.isdigit() else -1 for n in p.name.replace("-", ".").split(".")))


def sign_apk(unsigned: Path, out: Path, key: UploadKey) -> None:
    tools = build_tools()
    aligned = unsigned.with_name("aligned.apk")
    from_env = "env:TIMTAPPER_KS_PASS"
    command = [str(tools / "apksigner.bat"), "sign", "--ks", key.store, "--ks-key-alias", key.alias]
    command += ["--ks-pass", from_env, "--key-pass", from_env]
    # no v4 signature: its .idsig file serves only incremental adb installs, and a release ships the APK alone
    command += ["--v4-signing-enabled", "false", "--out", str(out), str(aligned)]
    try:
        subprocess.run([str(tools / "zipalign.exe"), "-f", "-p", "4", str(unsigned), str(aligned)], check=True)
        subprocess.run(command, check=True, env={**os.environ, "TIMTAPPER_KS_PASS": key.password})
    finally:
        aligned.unlink(missing_ok=True)  # a failed align or signature leaves no stray file in the build folder


def sign_bundle(unsigned: Path, out: Path, key: UploadKey) -> None:
    """An AAB is JAR-signed (apksigner can't sign one), as Google Play expects of an upload. It gets its release name
    only once signed, so a failure leaves no unsigned file that looks like a release."""
    signed = unsigned.with_name("signed.aab")
    shutil.copyfile(unsigned, signed)
    command = ["jarsigner", "-keystore", key.store, "-storepass:env", "TIMTAPPER_KS_PASS"]
    command += ["-keypass:env", "TIMTAPPER_KS_PASS", "-sigalg", "SHA256withRSA", "-digestalg", "SHA-256"]
    command += [str(signed), key.alias]
    env = {**os.environ, "TIMTAPPER_KS_PASS": key.password}
    try:
        subprocess.run(command, check=True, env=env, stdout=subprocess.DEVNULL)
        shutil.move(signed, out)
    finally:
        signed.unlink(missing_ok=True)
