/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:34:50.978225
+ Revised: 	2026/12/05 22:34:50.978225
*/

//! Keeping the Windows test window off the screen: DWM cloaking hides it from the desktop while WebView2 still
//! paints it, so captures and the developer tools see the real page (an invisible or minimised window stops
//! painting).

use dioxus::desktop::{tao::platform::windows::WindowExtWindows, window};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};

/// Cloaks the window, then shows it (it starts invisible so it never flashes), unless the test asked to see it.
pub fn cloak_unless_shown() {
    if super::window_shown() {
        return;
    }
    let desktop = window();
    let hwnd = desktop.window.hwnd();
    let cloak: i32 = 1;
    #[expect(
        unsafe_code,
        reason = "DwmSetWindowAttribute reads 4 bytes from a live i32 for this process's own window"
    )]
    // SAFETY: `hwnd` is this process's live window, the pointer is to a local i32 whose size is passed alongside
    let result = unsafe { DwmSetWindowAttribute(hwnd as _, DWMWA_CLOAK as u32, std::ptr::from_ref(&cloak).cast(), 4) };
    if result != 0 {
        tracing::error!(result, "driver: the window could not be cloaked, so it stays hidden");
        return;
    }
    desktop.window.set_visible(true);
    tracing::info!("driver: window cloaked");
}
