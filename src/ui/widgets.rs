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
            .gap_3()
            .child(
                div()
                    .relative()
                    .size(px(38.))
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
                            .w(px(118.))
                            .h(px(17.))
                            .text_color(self.rgb(TEXT)),
                    )
                    .child(
                        self.label("Uptime Tools", TEXT, 13.)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(self.label(format!("v{}", env!("CARGO_PKG_VERSION")), MUTED, 10.)),
            )
    }
}
