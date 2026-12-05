//! Shared panel renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn panel(&self, title: &str, count: usize, subtitle: &str, list: Div) -> Div {
        let ui = *self;
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .px_1()
                    .pb_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        ui.label(SharedString::from(title.to_owned()), TEXT, FONT_TITLE)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui.badge(count.to_string(), false)),
            )
            .child(
                ui.meta(SharedString::from(subtitle.to_owned()))
                    .px_1()
                    .pb_4()
                    .text_size(px(FONT_META)),
            )
            .child(list)
    }
    pub fn component_section(
        &self,
        title: &str,
        description: &str,
        content: impl IntoElement,
    ) -> Div {
        self.island()
            .p_5()
            .flex_shrink_0()
            .child(
                self.label(SharedString::from(title.to_owned()), TEXT, FONT_SECTION)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(self.meta(SharedString::from(description.to_owned())).mt_1())
            .child(div().mt_4().child(content))
    }
}
