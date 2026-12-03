//! Transparent Linux client surfaces; native Windows/macOS framing stays OS-owned.
use gpui::{Div, Stateful, Window, WindowBackgroundAppearance, prelude::*, px};

pub fn background() -> WindowBackgroundAppearance {
    if cfg!(target_os = "linux") {
        WindowBackgroundAppearance::Transparent
    } else {
        WindowBackgroundAppearance::Opaque
    }
}

pub fn surface(root: Stateful<Div>, window: &Window) -> Stateful<Div> {
    if cfg!(target_os = "linux") {
        root.rounded(px(corner_radius(
            window.is_maximized(),
            window.is_fullscreen(),
        )))
        .overflow_hidden()
    } else {
        root
    }
}

fn corner_radius(maximized: bool, fullscreen: bool) -> f32 {
    if maximized || fullscreen { 0. } else { 8. }
}

#[cfg(test)]
mod tests {
    use super::corner_radius;
    #[test]
    fn normal_window_rounds_but_work_area_and_fullscreen_are_filled() {
        assert_eq!(corner_radius(false, false), 8.);
        assert_eq!(corner_radius(true, false), 0.);
        assert_eq!(corner_radius(false, true), 0.);
        assert_eq!(corner_radius(true, true), 0.);
    }
}
