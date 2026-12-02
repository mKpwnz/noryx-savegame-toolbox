//! Shared visual primitives used by live pages and the component catalog.
use super::*;

impl Ui {
    pub(super) fn island(&self) -> Div {
        div().rounded_xl().bg(self.rgb(BG)).overflow_hidden()
    }

    pub(super) fn selection(&self, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
        div()
            .id(id)
            .rounded_lg()
            .cursor_pointer()
            .bg(self.rgb(if selected { ACCENT_BG } else { SURFACE }))
            .hover(|style| style.bg(self.rgb(if selected { ACCENT_BG } else { 0x26272F })))
    }

    pub(super) fn refresh_button(&self, id: &'static str, enabled: bool) -> Stateful<Div> {
        div()
            .id(id)
            .size(px(30.))
            .rounded_lg()
            .flex()
            .items_center()
            .justify_center()
            .bg(self.rgb(SURFACE))
            .opacity(if enabled { 1. } else { 0.45 })
            .when(enabled, |button| {
                button
                    .cursor_pointer()
                    .hover(|style| style.bg(self.rgb(0x26272F)))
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

    pub(super) fn brand(&self, width: f32) -> Div {
        div()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .px_4()
            .flex()
            .items_center()
            .gap_2()
            .window_control_area(WindowControlArea::Drag)
            .child(
                div()
                    .relative()
                    .size(px(30.))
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
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        svg()
                            .path("noryx-lettering.svg")
                            .w(px(104.))
                            .h(px(15.))
                            .text_color(self.rgb(TEXT)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                self.label("Uptime Tools", TEXT, 11.)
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
    }
}

impl Ui {
    pub(super) fn window_controls(&self, maximized: bool) -> Div {
        let mut controls = div().flex().items_center().gap_1().flex_shrink_0();
        for (id, icon, area) in [
            ("window-minimize", "minimize.svg", WindowControlArea::Min),
            (
                "window-maximize",
                if maximized {
                    "restore.svg"
                } else {
                    "maximize.svg"
                },
                WindowControlArea::Max,
            ),
            ("window-close", "close.svg", WindowControlArea::Close),
        ] {
            let close = area == WindowControlArea::Close;
            controls = controls.child(
                div()
                    .id(id)
                    .group(id)
                    .w(px(40.))
                    .h(px(34.))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .window_control_area(area)
                    .hover(|style| {
                        style
                            .bg(self.rgb(if close { 0xC42B1C } else { SURFACE }))
                            .text_color(self.rgb(if close { 0xFFFFFF } else { TEXT }))
                    })
                    .text_color(self.rgb(TEXT))
                    .child(
                        svg()
                            .path(icon)
                            .size(px(13.))
                            .text_color(self.rgb(TEXT))
                            .group_hover(id, |style| {
                                style.text_color(self.rgb(if close { 0xFFFFFF } else { TEXT }))
                            }),
                    ),
            );
        }
        controls
    }
}
