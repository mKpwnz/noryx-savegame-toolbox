//! Shared visual primitives used by live pages and the component catalog.
use super::*;

impl Ui {
    pub(super) fn island(&self) -> Div {
        div().rounded(px(8.)).bg(self.rgb(BG)).overflow_hidden()
    }

    pub(super) fn selection(&self, id: impl Into<ElementId>, selected: bool) -> Control {
        div()
            .id(id)
            .rounded(px(4.))
            .cursor_pointer()
            .bg(self.rgb(if selected { ACCENT_BG } else { SURFACE }))
            .map(|element| {
                motion::background(
                    element,
                    self.rgb(if selected { ACCENT_BG } else { SURFACE }),
                    self.rgb(if selected { ACCENT_BG } else { 0x26272F }),
                    0.,
                )
            })
    }

    pub(super) fn refresh_button(&self, id: &'static str, enabled: bool) -> Control {
        div()
            .id(id)
            .size(px(32.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .bg(self.rgb(SURFACE))
            .opacity(if enabled { 1. } else { 0.45 })
            .when(enabled, |button| button.cursor_pointer())
            .map(|element| {
                motion::background(
                    element,
                    self.rgb(SURFACE),
                    self.rgb(if enabled { 0x26272F } else { SURFACE }),
                    0.,
                )
            })
            .child(
                svg()
                    .path("refresh.svg")
                    .size(px(16.))
                    .text_color(self.rgb(TEXT)),
            )
    }

    pub(super) fn snapshot_badge(&self, kind: &str, modded: Option<bool>, pending: bool) -> Div {
        self.badge(
            crate::library::snapshot_status(kind, modded, pending),
            modded == Some(true),
        )
        .text_size(px(10.))
        .flex_shrink_0()
    }

    pub(super) fn brand(&self, width: f32, notice: Option<AnyElement>) -> Div {
        let compact = width < 280.;
        div()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .px(px(if compact { 8. } else { 16. }))
            .flex()
            .items_center()
            .gap(px(if compact { 4. } else { 8. }))
            .child(
                div()
                    .relative()
                    .size(px(if compact { 28. } else { 32. }))
                    .flex_shrink_0()
                    .child(
                        svg()
                            .path("noryx-symbol-accent.svg")
                            .absolute()
                            .inset_0()
                            .size_full()
                            .text_color(self.rgb(ACCENT)),
                    )
                    .child(
                        svg()
                            .path("noryx-symbol-light.svg")
                            .absolute()
                            .inset_0()
                            .size_full()
                            .text_color(self.rgb(TEXT)),
                    ),
            )
            .map(|brand| {
                brand.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            svg()
                                .path("noryx-lettering.svg")
                                .w(px(if compact { 88. } else { 104. }))
                                .h(px(15.))
                                .text_color(self.rgb(TEXT)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(if compact { 4. } else { 8. }))
                                .child(
                                    self.label(
                                        "Uptime Tools",
                                        TEXT,
                                        if compact { 9. } else { 11. },
                                    )
                                    .font_weight(FontWeight::MEDIUM),
                                )
                                .child(
                                    self.badge(format!("v{}", env!("CARGO_PKG_VERSION")), false)
                                        .text_size(px(9.))
                                        .px_1()
                                        .py(px(1.)),
                                ),
                        ),
                )
            })
            .child(div().flex_1().min_w_0())
            .children(notice)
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
            controls = controls.child(
                div()
                    .id(id)
                    .group(id)
                    .w(px(46.))
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.header_press = None;
                        cx.stop_propagation();
                        if let Err(error) = crate::native_window::request_action(window, area) {
                            this.fail(error);
                            cx.notify();
                        }
                    }))
                    .hover(|style| {
                        style
                            .bg(ui.rgb(if close { 0xC42B1C } else { SURFACE }))
                            .text_color(ui.rgb(if close { 0xFFFFFF } else { TEXT }))
                    })
                    .text_color(ui.rgb(TEXT))
                    .child(
                        svg()
                            .path(icon)
                            .size(px(16.))
                            .text_color(ui.rgb(TEXT))
                            .group_hover(id, |style| {
                                style.text_color(ui.rgb(if close { 0xFFFFFF } else { TEXT }))
                            }),
                    ),
            );
        }
        controls
    }
}

impl Ui {
    pub(super) fn sidebar_item(
        &self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        icon: &'static str,
        selected: bool,
    ) -> Control {
        self.selection(id, selected)
            .p_3()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_3()
            .child(
                svg()
                    .path(icon)
                    .size(px(18.))
                    .flex_shrink_0()
                    .text_color(self.rgb(if selected { ACCENT_TEXT } else { MUTED })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        self.label(title, if selected { ACCENT_TEXT } else { TEXT }, 13.)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(self.meta(description).text_size(px(11.)).mt_1()),
            )
    }
}
