//! Dialog entry point sharing the app-owned overlay backdrop.
use super::controls::{WindowExt, dialog::Dialog};
use gpui::{App, Window};
pub fn open<F>(window: &mut Window, cx: &mut App, build: F)
where
    F: Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
{
    super::backdrop::open(
        super::backdrop::Layer::Dialog,
        window,
        cx,
        move |window, cx| window.open_dialog(cx, build),
    );
}

/// Native hosts can cancel a pending asynchronous backdrop when their operation changes.
pub fn open_if<P, F>(window: &mut Window, cx: &mut App, allowed: P, build: F)
where
    P: Fn(&Window, &App) -> bool + 'static,
    F: Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
{
    super::backdrop::open(
        super::backdrop::Layer::Dialog,
        window,
        cx,
        move |window, cx| {
            if allowed(window, cx) {
                window.open_dialog(cx, build);
            } else {
                super::Root::update(window, cx, |root, _, _| root.dialog_backdrop = None);
            }
        },
    );
}
