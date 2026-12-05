//! Capture only this application's client surface, without the OS cursor.
use anyhow::{Context, Result, ensure};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{fs, path::Path};
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, Storage::Xps::PrintWindow, UI::WindowsAndMessaging::*,
};

pub fn own_window(window: &gpui::Window) -> Result<usize> {
    let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("Cannot access app window: {error:?}"))?
        .as_raw()
    else {
        anyhow::bail!("Windows capture required");
    };
    Ok(handle.hwnd.get() as usize)
}
pub fn capture(handle: usize, directory: &Path) -> Result<std::path::PathBuf> {
    let hwnd = handle as HWND;
    // SAFETY: the handle is obtained from our own GPUI window, never from a desktop/window scan.
    let (width, height, bytes) = unsafe { pixels(hwnd)? };
    fs::create_dir_all(directory)?;
    checked_directory(directory)?;
    let path = directory.join(format!("uptime-tools-{}.png", uuid::Uuid::new_v4()));
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)?;
    use image::ImageEncoder;
    image::codecs::png::PngEncoder::new(file).write_image(
        &bytes,
        width,
        height,
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(path)
}
unsafe fn pixels(hwnd: HWND) -> Result<(u32, u32, Vec<u8>)> {
    let mut pid = 0;
    // SAFETY: Win32 validates the app-owned handle and writes the bounded rectangle/PID outputs.
    let mut rect = RECT::default();
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    ensure!(
        pid == std::process::id(),
        "Capture target must be this process"
    );
    ensure!(
        unsafe { GetClientRect(hwnd, &mut rect) } != 0,
        "Cannot read app client bounds"
    );
    let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
    ensure!(
        (1..=4096).contains(&width) && (1..=4096).contains(&height),
        "Capture dimensions out of range"
    );
    let dc = unsafe { GetDC(hwnd) };
    ensure!(!dc.is_null(), "Cannot access app drawing surface");
    let memory = unsafe { CreateCompatibleDC(dc) };
    if memory.is_null() {
        unsafe {
            ReleaseDC(hwnd, dc);
        }
        anyhow::bail!("Cannot create capture surface");
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut data = std::ptr::null_mut();
    let bitmap = unsafe {
        CreateDIBSection(
            dc,
            &info,
            DIB_RGB_COLORS,
            &mut data,
            std::ptr::null_mut(),
            0,
        )
    };
    let result = (|| {
        ensure!(
            !bitmap.is_null() && !data.is_null(),
            "Cannot allocate capture pixels"
        );
        let previous = unsafe { SelectObject(memory, bitmap) };
        let printed = unsafe { PrintWindow(hwnd, memory, 3) };
        unsafe {
            SelectObject(memory, previous);
        }
        ensure!(printed != 0, "App content capture failed");
        let mut bytes = unsafe {
            std::slice::from_raw_parts(data.cast::<u8>(), width as usize * height as usize * 4)
        }
        .to_vec();
        for pixel in bytes.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
            pixel[3] = 255;
        }
        Ok((width as u32, height as u32, bytes))
    })();
    unsafe {
        if !bitmap.is_null() {
            DeleteObject(bitmap);
        }
        DeleteDC(memory);
        ReleaseDC(hwnd, dc);
    }
    result.context("Cannot capture this app without a cursor")
}

fn checked_directory(path: &Path) -> Result<()> {
    use std::os::windows::fs::MetadataExt;
    ensure!(
        path.is_absolute() && path.components().count() < 128,
        "Capture directory must be a bounded absolute path"
    );
    for ancestor in path.ancestors().take(128) {
        let metadata = fs::symlink_metadata(ancestor)?;
        ensure!(
            !metadata.file_type().is_symlink() && metadata.file_attributes() & 0x400 == 0,
            "Capture directory may not follow reparse points"
        );
    }
    Ok(())
}
pub fn show_without_activation(window: &gpui::Window) -> Result<()> {
    let handle = own_window(window)?;
    // SAFETY: this handle is obtained from the caller's own GPUI window.
    unsafe {
        ShowWindow(handle as HWND, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

/// Blurs only this process's client surface in memory; no desktop or file capture.
pub fn blurred_image(handle: usize) -> Result<std::sync::Arc<gpui::RenderImage>> {
    // SAFETY: pixels validates ownership, dimensions and all GDI resources.
    let (width, height, bytes) = unsafe { pixels(handle as HWND)? };
    let rgba = image::RgbaImage::from_raw(width, height, bytes).context("Invalid client image")?;
    let scale = (960. / width.max(height) as f32).min(1.);
    let reduced = image::imageops::resize(
        &rgba,
        (width as f32 * scale).max(1.) as u32,
        (height as f32 * scale).max(1.) as u32,
        image::imageops::FilterType::Triangle,
    );
    let mut blurred = image::imageops::blur(&reduced, 7.);
    // RenderImage consumes BGRA, unlike the PNG encoder above.
    for pixel in blurred.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Ok(std::sync::Arc::new(gpui::RenderImage::new(vec![
        image::Frame::new(blurred),
    ])))
}
