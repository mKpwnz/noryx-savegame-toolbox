//! Temporary app-owned memory blur; platforms without capture keep the dim layer.
#[cfg(windows)]
use super::controls::WindowExt;
#[cfg(windows)]
use gpui::AppContext;
use gpui::{App, Window};
#[derive(Clone, Copy)]
pub(super) enum Layer {
    Dialog,
    Sheet,
}
pub(super) fn open<F>(layer: Layer, window: &mut Window, cx: &mut App, action: F)
where
    F: FnOnce(&mut Window, &mut App) + 'static,
{
    #[cfg(windows)]
    {
        let active = match layer {
            Layer::Dialog => window.has_active_dialog(cx),
            Layer::Sheet => window.has_active_sheet(cx),
        };
        if active {
            action(window, cx);
            return;
        }
        if super::Root::read(window, cx).blur_pending {
            return;
        }
        if let Ok(hwnd) = crate::capture::own_window(window) {
            super::Root::update(window, cx, |root, _, _| root.blur_pending = true);
            let handle = window.window_handle();
            cx.spawn(async move |cx| {
                let image = match cx
                    .background_spawn(async move { crate::capture::blurred_image(hwnd) })
                    .await
                {
                    Ok(image) => Some(image),
                    Err(error) => {
                        eprintln!("App backdrop unavailable: {error:#}");
                        None
                    }
                };
                let _ = handle.update(cx, move |_, window, cx| {
                    super::Root::update(window, cx, |root, _, _| {
                        match layer {
                            Layer::Dialog => root.dialog_backdrop = image,
                            Layer::Sheet => root.sheet_backdrop = image,
                        }
                        root.blur_pending = false;
                    });
                    action(window, cx);
                });
            })
            .detach();
            return;
        }
    }
    #[cfg(not(windows))]
    let _ = layer;
    action(window, cx);
}
