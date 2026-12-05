//! Full-height island sheet sharing the app-owned overlay backdrop.
use super::controls::{WindowExt, sheet::Sheet};
use gpui::{App, Window};
pub fn open<F>(window: &mut Window, cx: &mut App, build: F)
where
    F: Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
{
    super::backdrop::open(
        super::backdrop::Layer::Sheet,
        window,
        cx,
        move |window, cx| window.open_sheet(cx, build),
    );
}
