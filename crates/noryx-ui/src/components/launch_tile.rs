//! Shared launch tile renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn launch_tile(
        &self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        icon: &'static str,
        highlighted: bool,
    ) -> Control {
        self.selection(id, highlighted)
            .w(px(196.))
            .h(px(196.))
            .flex_shrink_0()
            .p_5()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .text_center()
            .child(
                div()
                    .size(px(52.))
                    .rounded(px(8.))
                    .bg(self.rgb(ACCENT_BG))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path(icon)
                            .size(px(30.))
                            .text_color(self.rgb(ACCENT_TEXT)),
                    ),
            )
            .child(
                self.label(title, TEXT, FONT_SECTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .w_full(),
            )
            .child(self.meta(subtitle).w_full().text_size(px(FONT_SMALL)))
    }
}
