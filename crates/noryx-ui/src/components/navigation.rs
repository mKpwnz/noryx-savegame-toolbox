//! Shared navigation renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    /// A compact accent action; unlike a selection row, it never fills its parent.
    pub fn navigation_action(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: &'static str,
    ) -> Control {
        let base = self.rgb(ACCENT_BG).opacity(0.78);
        motion::background(
            div()
                .id(id)
                .w_auto()
                .flex_shrink_0()
                .h(px(34.))
                .px_3()
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .whitespace_nowrap()
                .child(
                    svg()
                        .path(icon)
                        .size(px(14.))
                        .flex_shrink_0()
                        .text_color(self.rgb(ACCENT_TEXT)),
                )
                .child(
                    self.navigation_label(label, ACCENT_TEXT, FONT_META)
                        .font_weight(FontWeight::MEDIUM),
                ),
            base,
            self.rgb(ACCENT_BG),
            0.,
        )
    }
    pub fn navigation_item(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        icon: &'static str,
        selected: bool,
    ) -> Control {
        let name = name.into();
        let base = self.rgb(if selected { SURFACE } else { SIDEBAR });
        motion::background(
            div()
                .id(id)
                .h(px(34.))
                .px_3()
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .child(
                    svg()
                        .path(icon)
                        .size(px(14.))
                        .text_color(self.rgb(if selected { ACCENT_TEXT } else { MUTED })),
                )
                .when(!name.is_empty(), |element| {
                    element.child(
                        self.navigation_label(name, if selected { TEXT } else { MUTED }, FONT_BODY)
                            .font_weight(FontWeight::MEDIUM),
                    )
                }),
            base,
            self.rgb(SURFACE),
            0.,
        )
    }
    /// A fixed icon-only destination using the same navigation style and hover behavior.
    pub fn navigation_icon(
        &self,
        id: impl Into<ElementId>,
        icon: &'static str,
        selected: bool,
    ) -> Control {
        self.navigation_item(id, "", icon, selected)
            .w(px(34.))
            .px_0()
            .gap_0()
            .flex_shrink_0()
            .justify_center()
    }
    /// One-line navigation box. Optical correction belongs to fonts::FontProfile.
    pub fn navigation_label(&self, text: impl Into<SharedString>, color: u32, size: f32) -> Div {
        self.label(text, color, size)
            .line_height(px(20.))
            .min_h(px(20.))
            .justify_center()
    }
}
