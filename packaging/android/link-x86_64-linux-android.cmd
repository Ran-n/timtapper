@echo off
:: -----------------------------------------------------------------------------
::+ Authors: 	Ran# <ran.hash@proton.me>
::+ Created: 	2026/12/02 08:35:26.596727
::+ Revised: 	2026/12/02 08:35:26.596727
:: -----------------------------------------------------------------------------

rem Links x86_64-linux-android for dx on Windows: see ndk_link.py.
python "%~dp0ndk_link.py" x86_64-linux-android28 %*
