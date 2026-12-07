#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/02 08:35:26.659075
Revised: 2026/12/05 21:44:47.249785

Link an Android build with the NDK's clang, working around dx 0.7.10 on Windows.

dx hands the linker its arguments as `@file`, one argument per line, with Windows paths. clang reads such a
file with GNU quoting, where a backslash escapes the next character, so every path arrives without its
separators and the link fails ("no such file or directory: 'D:Usersanxol...'"). This rewrites the file with
forward slashes and quotes each argument, then runs clang for the target and API level dx itself would use.

Usage (from the per-target .cmd wrappers that .cargo/config.toml names): ndk_link.py <clang-target> @<args-file>
Needs NDK_HOME (or ANDROID_HOME with one NDK installed).
"""

import os
import subprocess
import sys
from pathlib import Path


def ndk_clang() -> Path:
    ndk = os.environ.get("NDK_HOME") or os.environ.get("ANDROID_NDK_HOME")
    if not ndk:
        sdk = Path(os.environ["ANDROID_HOME"])
        versions = sorted((sdk / "ndk").iterdir())
        if not versions:
            raise SystemExit("no NDK under ANDROID_HOME/ndk: set NDK_HOME")
        ndk = str(versions[-1])
    return Path(ndk) / "toolchains" / "llvm" / "prebuilt" / "windows-x86_64" / "bin" / "clang.exe"


def rewritten(args_file: Path) -> Path:
    lines = [line for line in args_file.read_text(encoding="utf-8").splitlines() if line]
    quoted = ['"' + line.replace("\\", "/").replace('"', '\\"') + '"' for line in lines]
    out = args_file.with_suffix(args_file.suffix + ".fixed")
    out.write_text("\n".join(quoted), encoding="utf-8")
    return out


def main() -> int:
    target, *rest = sys.argv[1:]
    args = [f"@{rewritten(Path(a[1:]))}" if a.startswith("@") else a.replace("\\", "/") for a in rest]
    return subprocess.run([str(ndk_clang()), f"--target={target}", *args], check=False).returncode


if __name__ == "__main__":
    sys.exit(main())
