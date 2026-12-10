#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/06 01:47:34.487487
Revised: 2026/12/10 22:36:44.045116

A Windows file dialog of the driven app, answered with window messages: found among the app's windows, cloaked at
once (it never shows on the person's screen), its file name set and Open pressed, all by posted or sent messages,
never the person's mouse or keyboard.
"""

import ctypes
import sys
import time
from ctypes import wintypes

# Windows only; elsewhere (the Linux CI) the module still imports, so the suites that use it are collected and
# deselected by their markers
if sys.platform == "win32":
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    dwmapi = ctypes.WinDLL("dwmapi")

DIALOG_CLASS = "#32770"  # a Windows dialog box's window class
FILE_NAME_BOX = 0x047C  # the file name combo box's control id (cmb13) in the common file dialogs
WM_SETTEXT, WM_COMMAND, WM_CLOSE = 0x000C, 0x0111, 0x0010
IDOK = 1
DWMWA_CLOAK = 13


def dialogs_of(pid: int) -> list[int]:
    """The dialog boxes process `pid` shows (cloaked or not); one still being made isn't listed, since it resets
    its fields when it shows."""
    found = []
    proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def visit(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        name = ctypes.create_unicode_buffer(64)
        user32.GetClassNameW(hwnd, name, 64)
        if owner.value == pid and name.value == DIALOG_CLASS and user32.IsWindowVisible(hwnd):
            found.append(hwnd)
        return True

    user32.EnumWindows(proc(visit), 0)
    return found


def dialog_of(pid: int, timeout: float = 10.0) -> int:
    """The dialog box `pid` opens, cloaked as soon as it is found."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        found = dialogs_of(pid)
        if found:
            cloak = ctypes.c_int(1)
            dwmapi.DwmSetWindowAttribute(found[0], DWMWA_CLOAK, ctypes.byref(cloak), ctypes.sizeof(cloak))
            return found[0]
        time.sleep(0.1)
    raise AssertionError("no dialog showed")


def visible_file_name_edits(dialog: int) -> list[int]:
    """The visible edit fields carrying the file name box's id among `dialog`'s windows."""
    found = []
    proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def visit(hwnd, _):
        name = ctypes.create_unicode_buffer(64)
        user32.GetClassNameW(hwnd, name, 64)
        if name.value == "Edit" and user32.GetDlgCtrlID(hwnd) == FILE_NAME_BOX and user32.IsWindowVisible(hwnd):
            found.append(hwnd)
        return True

    user32.EnumChildWindows(dialog, proc(visit), 0)
    return found


def file_name_edits(dialog: int, timeout: float = 5.0) -> list[int]:
    """The visible edit field of the dialog's file name box (deep inside the Explorer-style dialog), once shown."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        found = visible_file_name_edits(dialog)
        if found:
            return found
        time.sleep(0.1)
    raise AssertionError("the dialog has no file name box")


def open_file(pid: int, path: str) -> None:
    """Answers the open dialog of `pid` with `path`."""
    dialog = dialog_of(pid)
    for edit in file_name_edits(dialog):
        user32.SendMessageW(edit, WM_SETTEXT, 0, ctypes.c_wchar_p(path))
    user32.PostMessageW(dialog, WM_COMMAND, IDOK, user32.GetDlgItem(dialog, IDOK))  # as the Open button sends it


def close_dialog(pid: int) -> None:
    """Cancels the dialog `pid` opens."""
    user32.PostMessageW(dialog_of(pid), WM_CLOSE, 0, 0)
