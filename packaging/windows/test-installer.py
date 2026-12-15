#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 02:41:31.076937
Revised: 2026/12/14 19:42:35.254781

Test the Windows installer end to end: install fresh into a folder already holding other files, then upgrade it, and
check they are kept, then install silently into a scratch folder (desktop shortcut on), check the program, the
installed-app record, both shortcuts and `timtapper --version`, install again over it, uninstall, and fail if anything
is left. Run locally and by CI before a release is uploaded.

It refuses to run beside a real installation (its record, its folder or its shortcuts), and only ever deletes its
own scratch folder under target/.

With `--over <older setup>` (the Python app's `timtapper-1.5.0-windows-x64-setup.exe`) it first installs that release,
then checks the upgrade leaves exactly the new program in its folder. The data folder is never touched: no
installer writes it and the test never starts the app beyond `--version`.

Usage: python packaging/windows/test-installer.py [--setup dist/timtapper-<version>-windows-x86_64-setup.exe]
       [--over dist/timtapper-1.5.0-windows-x64-setup.exe]
"""

import argparse
import shutil
import subprocess
import sys
import time
import tomllib
from pathlib import Path

if sys.platform == "win32":  # imported by tests collected on the Linux CI too
    import winreg

ROOT = Path(__file__).resolve().parents[2]
SCRATCH = ROOT / "target" / "installer-test"
UNINSTALL_KEY = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{C05E84E0-BC94-4C61-91D8-AFDD3726A92E}_is1"
SILENT = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER"]


def version() -> str:
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]


def folder(name: str) -> Path:
    """A shell folder ("Desktop", "Programs") as Windows resolves it (it may be redirected, e.g. to OneDrive)."""
    script = f"[Environment]::GetFolderPath('{name}')"
    out = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True, check=True)
    return Path(out.stdout.strip())


def shortcuts() -> list[Path]:
    return [folder("Programs") / "Timtapper.lnk", folder("Desktop") / "Timtapper.lnk"]


def shortcut_target(link: Path) -> Path:
    script = f"(New-Object -ComObject WScript.Shell).CreateShortcut('{link}').TargetPath"
    out = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True, check=True)
    return Path(out.stdout.strip())


def record() -> dict[str, str] | None:
    try:
        key = winreg.OpenKey(winreg.HKEY_CURRENT_USER, UNINSTALL_KEY)
    except FileNotFoundError:
        return None
    with key:
        values = {}
        for name in ("DisplayName", "DisplayVersion", "InstallLocation", "Publisher"):
            try:
                values[name] = str(winreg.QueryValueEx(key, name)[0])
            except FileNotFoundError:
                continue
        return values


def refuse_beside_a_real_install() -> None:
    real = Path.home() / "AppData" / "Local" / "Programs" / "Timtapper"
    found = [str(p) for p in [real, *shortcuts()] if p.exists()]
    if record() is not None:
        found.append(rf"HKCU\{UNINSTALL_KEY}")
    if found:
        raise SystemExit("a real installation exists; not testing beside it:\n  " + "\n  ".join(found))


def install(setup: Path, target: Path) -> None:
    subprocess.run([str(setup), *SILENT, f"/DIR={target}", "/TASKS=desktopicon"], check=True)


INSTALLED = {"timtapper.exe", "timtapper.ico", "unins000.dat", "unins000.exe"}


def check_installed(target: Path, expected: str) -> None:
    exe = target / "timtapper.exe"
    assert exe.is_file(), f"no {exe}"
    found = {p.relative_to(target).as_posix() for p in target.rglob("*")}
    assert found == INSTALLED, f"the folder holds more or less than the program: {sorted(found ^ INSTALLED)}"
    values = record()
    assert values is not None, "no installed-app record"
    assert values.get("DisplayName") == "Timtapper", values
    assert values.get("DisplayVersion") == expected, values
    for link in shortcuts():
        assert link.is_file(), f"no {link}"
        assert shortcut_target(link).resolve() == exe.resolve(), f"{link} points elsewhere"
    printed = subprocess.run([str(exe), "--version"], capture_output=True, text=True, timeout=30, check=True)
    assert printed.stdout.strip() == f"Timtapper {values['DisplayVersion']}", printed.stdout


def uninstall(target: Path) -> None:
    uninstaller = target / "unins000.exe"
    subprocess.run([str(uninstaller), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"], check=True)
    deadline = time.monotonic() + 30  # the uninstaller finishes in a copy of itself
    while time.monotonic() < deadline and (target.exists() or record() is not None):
        time.sleep(0.5)
    left = [str(p) for p in [*target.rglob("*"), target, *shortcuts()] if p.exists()]
    if record() is not None:
        left.append("the installed-app record")
    assert not left, f"the uninstaller left: {left}"


def check_fresh_install_keeps_others(setup: Path) -> None:
    """A first install into a folder the person chose that holds their own files (Downloads, say) adds the program
    and deletes nothing, nor does an upgrade over it (which Windows' record then names); the uninstaller then takes
    only the program."""
    chosen = SCRATCH / "Chosen"
    theirs = [chosen / "mine.txt", chosen / "sub" / "also mine.txt"]
    for path in theirs:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("kept", encoding="utf-8")
    install(setup, chosen)
    assert all(p.is_file() for p in theirs), f"a fresh install deleted files it didn't put there: {theirs}"
    assert (chosen / "timtapper.exe").is_file(), "no program"
    install(setup, chosen)  # an upgrade, now that Windows' record names the folder
    assert all(p.is_file() for p in theirs), f"an upgrade deleted files it didn't put there: {theirs}"
    assert (chosen / "timtapper.exe").is_file(), "no program after the upgrade"
    subprocess.run([str(chosen / "unins000.exe"), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"], check=True)
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline and ((chosen / "timtapper.exe").exists() or record() is not None):
        time.sleep(0.5)
    assert record() is None, "the uninstaller left the installed-app record"
    assert not (chosen / "timtapper.exe").exists(), "the uninstaller left the program"
    assert all(p.is_file() for p in theirs), f"the uninstaller deleted files it didn't put there: {theirs}"


def clean_up() -> None:
    """Whatever a failed run left that is this test's own (it points into the scratch folder): the record and the
    shortcuts; then the scratch folder."""
    values = record()
    location = Path(values.get("InstallLocation", "")).resolve() if values is not None else None
    if location is not None and SCRATCH.resolve() in location.parents:
        if (location / "unins000.exe").is_file():
            subprocess.run(
                [str(location / "unins000.exe"), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"], check=False
            )
            time.sleep(3)
        if record() is not None:
            winreg.DeleteKey(winreg.HKEY_CURRENT_USER, UNINSTALL_KEY)
    for link in shortcuts():
        if link.is_file() and SCRATCH.resolve() in shortcut_target(link).resolve().parents:
            link.unlink()
    shutil.rmtree(SCRATCH, ignore_errors=True)


def main() -> None:
    parser = argparse.ArgumentParser(description="Test the Windows installer end to end.")
    parser.add_argument("--setup", type=Path, default=ROOT / "dist" / f"timtapper-{version()}-windows-x86_64-setup.exe")
    parser.add_argument("--over", type=Path, help="an older release's installer (the Python app's) to upgrade from")
    args = parser.parse_args()
    for setup in (args.setup, args.over):
        if setup is not None and not setup.is_file():
            raise SystemExit(f"{setup} is missing: build it first (packaging/windows/build-installer.py)")
    refuse_beside_a_real_install()
    if SCRATCH.resolve().parent != (ROOT / "target").resolve():
        raise SystemExit(f"{SCRATCH} isn't in the build folder: not deleting it")
    shutil.rmtree(SCRATCH, ignore_errors=True)
    target = SCRATCH / "Timtapper"
    try:
        check_fresh_install_keeps_others(args.setup)
        if args.over:
            install(args.over, target)  # the older release's own files, which the upgrade must clear away
            assert record() is not None, f"{args.over} left no installed-app record"
        install(args.setup, target)
        check_installed(target, version())
        install(args.setup, target)  # again, over itself
        check_installed(target, version())
        uninstall(target)
    finally:
        clean_up()
    print("installer test passed")


if __name__ == "__main__":
    sys.exit(main())
