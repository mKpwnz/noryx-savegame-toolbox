//! Restrict native maximization to the current monitor work area, preserving GPUI handling.
use anyhow::{Result, ensure};
use std::mem::size_of;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{MINMAXINFO, WM_GETMINMAXINFO, WM_NCDESTROY},
    },
};

const SUBCLASS_ID: usize = 0x4E4F5259;

fn bounds(monitor: RECT, work: RECT) -> Option<(POINT, POINT)> {
    if work.left < monitor.left
        || work.top < monitor.top
        || work.right > monitor.right
        || work.bottom > monitor.bottom
    {
        return None;
    }
    let width = work.right.checked_sub(work.left)?;
    let height = work.bottom.checked_sub(work.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    Some((
        POINT {
            x: work.left.checked_sub(monitor.left)?,
            y: work.top.checked_sub(monitor.top)?,
        },
        POINT {
            x: width,
            y: height,
        },
    ))
}

pub(super) fn install(hwnd: HWND) -> Result<()> {
    ensure!(
        !hwnd.is_null(),
        "Cannot set maximize bounds without a window"
    );
    // SAFETY: configuration runs on this window's UI thread. No state pointer is retained.
    ensure!(
        unsafe { SetWindowSubclass(hwnd, Some(procedure), SUBCLASS_ID, 0) } != 0,
        "Cannot configure native work-area maximization"
    );
    Ok(())
}

unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    // SAFETY: messages and their payloads originate from Windows for this owned window.
    unsafe {
        if message == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(hwnd, Some(procedure), id);
        }
        // Forward first so GPUI keeps its minimum size and ordinary window behavior.
        let result = DefSubclassProc(hwnd, message, wparam, lparam);
        if message == WM_GETMINMAXINFO && lparam != 0 {
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !monitor.is_null()
                && GetMonitorInfoW(monitor, &mut info) != 0
                && let Some((position, size)) = bounds(info.rcMonitor, info.rcWork)
            {
                let limits = &mut *(lparam as *mut MINMAXINFO);
                limits.ptMaxPosition = position;
                limits.ptMaxSize = size;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taskbar_edges_and_negative_monitor_coordinates_bound_maximization() {
        let monitor = RECT {
            left: -1920,
            top: -100,
            right: 0,
            bottom: 980,
        };
        for (work, expected) in [
            (
                RECT {
                    bottom: 932,
                    ..monitor
                },
                (0, 0, 1920, 1032),
            ),
            (
                RECT {
                    top: -52,
                    ..monitor
                },
                (0, 48, 1920, 1032),
            ),
            (
                RECT {
                    left: -1872,
                    ..monitor
                },
                (48, 0, 1872, 1080),
            ),
            (
                RECT {
                    right: -48,
                    ..monitor
                },
                (0, 0, 1872, 1080),
            ),
            (monitor, (0, 0, 1920, 1080)),
        ] {
            let (position, size) = bounds(monitor, work).unwrap();
            assert_eq!((position.x, position.y, size.x, size.y), expected);
        }
    }

    #[test]
    fn invalid_or_overflowing_work_areas_leave_windows_limits_untouched() {
        let monitor = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        for work in [
            RECT {
                left: -1,
                ..monitor
            },
            RECT {
                right: 1921,
                ..monitor
            },
            RECT {
                top: 1080,
                ..monitor
            },
            RECT {
                bottom: -1,
                ..monitor
            },
        ] {
            assert!(bounds(monitor, work).is_none());
        }
        let enormous = RECT {
            left: i32::MIN,
            right: i32::MAX,
            ..monitor
        };
        assert!(bounds(enormous, enormous).is_none());
    }
}
