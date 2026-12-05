//! Shared settings row renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn row(
        &self,
        title: &str,
        description: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Div {
        let ui = *self;
        div()
            .p_4()
            .mb_2()
            .rounded(px(4.))
            .bg(ui.rgb(BG))
            .flex()
            .items_center()
            .gap_6()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        ui.navigation_label(SharedString::from(title.to_owned()), TEXT, FONT_BODY)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(ui.meta(description).mt_2()),
            )
            .child(control)
    }
    pub fn read_only(&self, value: impl Into<SharedString>) -> Div {
        div()
            .flex()
            .flex_col()
            .items_end()
            .gap_1()
            .max_w(px(360.))
            .child(self.label(value, TEXT, FONT_BODY))
            .child(self.label("Read only", MUTED, FONT_SMALL))
    }
    pub fn info_row(
        &self,
        title: &str,
        description: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Div {
        self.row(title, description, self.read_only(value))
    }
}
