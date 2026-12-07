@echo off
:: -----------------------------------------------------------------------------
::+ Authors: 	Ran# <ran.hash@proton.me>
::+ Created: 	2026/12/02 08:35:26.471639
::+ Revised: 	2026/12/02 08:35:26.471639
:: -----------------------------------------------------------------------------

rem Links aarch64-linux-android for dx on Windows: see ndk_link.py.
python "%~dp0ndk_link.py" aarch64-linux-android28 %*
