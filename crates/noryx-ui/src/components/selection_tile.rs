//! Shared selection tile renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn selection(&self, id: impl Into<ElementId>, selected: bool) -> Control {
        div()
            .id(id)
            .w_full()
            .min_w_0()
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
    pub fn choice(
        &self,
        id: String,
        title: String,
        description: String,
        selected: bool,
    ) -> Control {
        let ui = *self;
        ui.selection(SharedString::from(id), selected)
            .p_4()
            .w(px(210.))
            .child(
                ui.label(title, if selected { ACCENT_TEXT } else { TEXT }, FONT_BODY)
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(ui.meta(description).mt_2().text_size(px(FONT_SMALL)))
    }
}
