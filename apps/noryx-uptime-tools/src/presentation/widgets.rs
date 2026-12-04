//! Shared visual primitives used by live pages and the component catalog.
use super::*;

impl Ui {
    pub(super) fn snapshot_badge(&self, kind: &str, modded: Option<bool>, pending: bool) -> Div {
        self.badge(
            crate::library::snapshot_status(kind, modded, pending),
            modded == Some(true),
        )
        .text_size(px(noryx_ui::FONT_SMALL))
        .flex_shrink_0()
    }
}

impl Manager {
    pub(super) fn window_controls(&self, maximized: bool, cx: &Context<Self>) -> Div {
        let ui = self.ui;
        let mut controls = div().flex().items_center().flex_shrink_0();
        for (id, icon, area) in [
            (
                "window-minimize",
                "minimize.svg",
                crate::native_window::Action::Minimize,
            ),
            (
                "window-maximize",
                if maximized {
                    "restore.svg"
                } else {
                    "maximize.svg"
                },
                crate::native_window::Action::ToggleMaximize,
            ),
            (
                "window-close",
                "close.svg",
                crate::native_window::Action::Close,
            ),
        ] {
            let close = area == crate::native_window::Action::Close;
            controls = controls.child(ui.caption_button(id, icon, close).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.header.release();
                    cx.stop_propagation();
                    if let Err(error) = crate::native_window::request_action(window, area) {
                        this.fail(error);
                        cx.notify();
                    }
                },
            )));
        }
        controls
    }
}
