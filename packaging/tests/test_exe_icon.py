#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/13 08:25:43.406202
Revised: 2026/12/13 08:25:43.406202

The Windows exe carries the app's icon (packaging/windows/timtapper.ico, through Dioxus.toml's `[bundle] icon`) as
resource 32512, the one Explorer shows for the file and the window and taskbar take: 2.0.0 shipped Dioxus' own there.
Read straight out of the built exe's resources and compared, image by image, with the .ico.
"""

import ctypes
import struct
import sys
from ctypes import wintypes
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from app_icon import FAVICON  # packaging/, found through the path above

pytestmark = [pytest.mark.rust_windows, pytest.mark.regression]

APP_ICON = 32512  # IDI_APPLICATION: dx's resource id for the app icon, which dioxus-desktop loads for the window
RT_ICON, RT_GROUP_ICON = 3, 14
LOAD_LIBRARY_AS_DATAFILE = 0x2


def ico_images(data: bytes) -> list[bytes]:
    """The images of an .ico file, in its directory's order."""
    _, _, count = struct.unpack_from("<HHH", data)
    entries = [struct.unpack_from("<8xII", data, 6 + 16 * i) for i in range(count)]
    return [data[offset : offset + size] for size, offset in entries]


def resource_api() -> ctypes.WinDLL:
    """kernel32 with the resource functions' types set."""
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.LoadLibraryExW.restype = wintypes.HMODULE
    kernel32.LoadLibraryExW.argtypes = [wintypes.LPCWSTR, wintypes.HANDLE, wintypes.DWORD]
    kernel32.FindResourceW.restype = wintypes.HANDLE
    kernel32.FindResourceW.argtypes = [wintypes.HMODULE, ctypes.c_void_p, ctypes.c_void_p]
    kernel32.LoadResource.restype = wintypes.HANDLE
    kernel32.LoadResource.argtypes = [wintypes.HMODULE, wintypes.HANDLE]
    kernel32.LockResource.restype = ctypes.c_void_p
    kernel32.LockResource.argtypes = [wintypes.HANDLE]
    kernel32.SizeofResource.argtypes = [wintypes.HMODULE, wintypes.HANDLE]
    kernel32.FreeLibrary.argtypes = [wintypes.HMODULE]
    return kernel32


def exe_icon_images(exe: Path, group: int) -> list[bytes]:
    """The images of `exe`'s icon group `group`, in its directory's order."""
    kernel32 = resource_api()
    module = kernel32.LoadLibraryExW(str(exe), None, LOAD_LIBRARY_AS_DATAFILE)
    if not module:
        raise ctypes.WinError(ctypes.get_last_error())

    def resource(kind: int, name: int) -> bytes:
        found = kernel32.FindResourceW(module, name, kind)
        if not found:
            raise AssertionError(f"{exe.name} has no resource {kind}/{name}")
        return ctypes.string_at(
            kernel32.LockResource(kernel32.LoadResource(module, found)), kernel32.SizeofResource(module, found)
        )

    try:
        directory = resource(RT_GROUP_ICON, group)
        _, _, count = struct.unpack_from("<HHH", directory)
        ids = [struct.unpack_from("<12xH", directory, 6 + 14 * i)[0] for i in range(count)]
        return [resource(RT_ICON, icon) for icon in ids]
    finally:
        kernel32.FreeLibrary(module)


def test_the_exe_carries_the_apps_icon(plain_built):
    images = exe_icon_images(plain_built / "timtapper.exe", APP_ICON)
    assert images == ico_images(FAVICON.read_bytes())
