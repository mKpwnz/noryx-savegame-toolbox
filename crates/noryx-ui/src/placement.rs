//! DPI-aware startup geometry with a five-percent margin on each side.
use gpui::*;

pub fn fit_window(work: Bounds<Pixels>, preferred: Size<Pixels>) -> Option<Bounds<Pixels>> {
    let (width, height) = (work.size.width / px(1.), work.size.height / px(1.));
    let (want_width, want_height) = (preferred.width / px(1.), preferred.height / px(1.));
    if ![
        work.origin.x / px(1.),
        work.origin.y / px(1.),
        width,
        height,
        want_width,
        want_height,
    ]
    .iter()
    .all(|value| value.is_finite())
        || width <= 0.
        || height <= 0.
        || want_width <= 0.
        || want_height <= 0.
    {
        return None;
    }
    let fitted = size(
        px((width * 0.9).floor().min(want_width)),
        px((height * 0.9).floor().min(want_height)),
    );
    if fitted.width < px(1.) || fitted.height < px(1.) {
        return None;
    }
    Some(Bounds::centered_at(work.center(), fitted))
}

/// GPUI display coordinates are logical pixels. Native Windows work areas exclude taskbars.
pub fn primary_work_area(display_bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    #[cfg(windows)]
    if let Some(work) = windows_work_area(display_bounds) {
        return work;
    }
    display_bounds
}
#[cfg(windows)]
fn windows_work_area(display: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    use std::mem::size_of;
    use windows_sys::Win32::{
        Foundation::POINT,
        Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint},
    };
    // SAFETY: monitor metadata is read into an initialized local structure; no window/state is modified.
    let info = unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        info
    };
    let monitor = info.rcMonitor;
    let work = info.rcWork;
    let width = monitor.right.checked_sub(monitor.left)? as f32;
    let height = monitor.bottom.checked_sub(monitor.top)? as f32;
    if width <= 0.
        || height <= 0.
        || work.left < monitor.left
        || work.top < monitor.top
        || work.right > monitor.right
        || work.bottom > monitor.bottom
        || work.right <= work.left
        || work.bottom <= work.top
    {
        return None;
    }
    let sx = display.size.width / px(1.) / width;
    let sy = display.size.height / px(1.) / height;
    if !sx.is_finite() || !sy.is_finite() || sx <= 0. || sy <= 0. {
        return None;
    }
    Some(Bounds::new(
        display.origin
            + point(
                px((work.left - monitor.left) as f32 * sx),
                px((work.top - monitor.top) as f32 * sy),
            ),
        size(
            px((work.right - work.left) as f32 * sx),
            px((work.bottom - work.top) as f32 * sy),
        ),
    ))
}
#[cfg(test)]
mod tests {
    use super::fit_window;
    use gpui::{Bounds, point, px, size};
    #[test]
    fn preferred_size_only_fits_when_each_side_keeps_five_percent() {
        for (width, height) in [(1920., 1040.), (1778., 1000.), (2560., 1400.)] {
            let work = Bounds::new(point(px(0.), px(0.)), size(px(width), px(height)));
            let fitted = fit_window(work, size(px(1600.), px(900.))).unwrap();
            assert_eq!(fitted.size, size(px(1600.), px(900.)));
            assert!(fitted.left() >= px(width * 0.05) && fitted.top() >= px(height * 0.05));
        }
    }
    #[test]
    fn smaller_and_scaled_work_areas_clip_each_axis_and_keep_the_center() {
        for (width, height) in [(1366., 728.), (1280., 672.), (1092., 580.), (2560., 900.)] {
            let work = Bounds::new(point(px(-2000.), px(50.)), size(px(width), px(height)));
            let fitted = fit_window(work, size(px(1600.), px(900.))).unwrap();
            assert_eq!(fitted.center(), work.center());
            assert!(fitted.left() >= work.left() + px(width * 0.05));
            assert!(fitted.top() >= work.top() + px(height * 0.05));
            assert!(fitted.right() <= work.right() - px(width * 0.05));
            assert!(fitted.bottom() <= work.bottom() - px(height * 0.05));
            assert!(fitted.size.width <= px(1600.) && fitted.size.height <= px(900.));
        }
        assert_eq!(
            fit_window(
                Bounds::new(point(px(0.), px(0.)), size(px(1280.), px(672.))),
                size(px(1600.), px(900.))
            )
            .unwrap()
            .size,
            size(px(1152.), px(604.))
        );
    }
    #[test]
    fn invalid_geometry_is_rejected() {
        for width in [0., -1., f32::NAN, f32::INFINITY] {
            assert!(
                fit_window(
                    Bounds::new(point(px(0.), px(0.)), size(px(width), px(900.))),
                    size(px(1600.), px(900.))
                )
                .is_none()
            );
        }
    }
}
