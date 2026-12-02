//! Windows owns caption hit-testing, dragging, resize, snap, minimize and maximize/restore.
use anyhow::{Result, ensure};
use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{mem::size_of, ptr::null};
use windows_sys::Win32::{
    Foundation::*, Graphics::Dwm::DwmSetWindowAttribute, System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::*,
};

fn native_style(current: isize) -> isize {
    current
        | WS_CAPTION as isize
        | WS_SYSMENU as isize
        | WS_THICKFRAME as isize
        | WS_MINIMIZEBOX as isize
        | WS_MAXIMIZEBOX as isize
}

pub fn icons_available() -> bool {
    // SAFETY: resource 1 is embedded at build time; shared icons remain owned by the module.
    unsafe {
        let module = GetModuleHandleW(null());
        !module.is_null()
            && !LoadImageW(module, 1usize as _, IMAGE_ICON, 32, 32, LR_SHARED).is_null()
            && !LoadImageW(module, 1usize as _, IMAGE_ICON, 16, 16, LR_SHARED).is_null()
    }
}

pub fn configure(window: &Window) -> Result<()> {
    let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("Cannot access native window: {error:?}"))?
        .as_raw()
    else {
        anyhow::bail!("A native Windows window is required");
    };
    let hwnd = handle.hwnd.get() as HWND;
    ensure!(
        !hwnd.is_null() && icons_available(),
        "Native window or embedded NORYX icon is missing"
    );
    // SAFETY: HWND belongs to this GPUI window. Caption state remains OS-owned; no subclassing.
    unsafe {
        let style = native_style(GetWindowLongPtrW(hwnd, GWL_STYLE));
        SetLastError(0);
        let previous = SetWindowLongPtrW(hwnd, GWL_STYLE, style);
        ensure!(
            previous != 0 || GetLastError() == 0,
            "Cannot configure native caption style"
        );
        let module = GetModuleHandleW(null());
        for (kind, size) in [(ICON_SMALL, 16), (ICON_BIG, 32)] {
            let icon = LoadImageW(module, 1usize as _, IMAGE_ICON, size, size, LR_SHARED);
            ensure!(!icon.is_null(), "Cannot load NORYX window icon");
            SendMessageW(hwnd, WM_SETICON, kind as usize, icon as isize);
        }
        let dark: i32 = 1;
        let caption: u32 = 0x001C1717; // COLORREF: #17171c.
        let text: u32 = 0x00F1EFEF;
        let border: u32 = 0x00342B2A;
        // Older Windows builds may ignore color attributes; native controls still work.
        for (attribute, value) in [
            (20, &dark as *const _ as *const _),
            (35, &caption as *const _ as *const _),
            (36, &text as *const _ as *const _),
            (34, &border as *const _ as *const _),
        ] {
            let _ = DwmSetWindowAttribute(hwnd, attribute, value, size_of::<u32>() as u32);
        }
        ensure!(
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED
            ) != 0,
            "Cannot refresh native window frame"
        );
        let installed = GetWindowLongPtrW(hwnd, GWL_STYLE);
        ensure!(
            installed & WS_OVERLAPPEDWINDOW as isize == WS_OVERLAPPEDWINDOW as isize,
            "Windows caption controls are incomplete"
        );
    }
    Ok(())
}

pub fn asset_report() -> Result<serde_json::Value> {
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/noryx.ico"));
    ensure!(
        bytes.len() > 118 && bytes[..4] == [0, 0, 1, 0],
        "Invalid embedded icon container"
    );
    ensure!(icons_available(), "EXE icon resources could not be loaded");
    Ok(
        serde_json::json!({"product":"NORYX Savegame Toolbox", "version":env!("CARGO_PKG_VERSION"),
        "icon_frames":u16::from_le_bytes([bytes[4], bytes[5]]), "exe_icon_resource":true,
        "caption":"native_windows", "style_contract":true}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_style_includes_native_controls_and_retains_existing_bits() {
        let custom = WS_CLIPCHILDREN as isize;
        let result = native_style(custom);
        assert_eq!(
            result & WS_OVERLAPPEDWINDOW as isize,
            WS_OVERLAPPEDWINDOW as isize
        );
        assert_ne!(result & custom, 0);
    }
}
