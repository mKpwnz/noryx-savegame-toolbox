//! Shared menu renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn menu_trigger(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        open: bool,
    ) -> Control {
        motion::background(
            div()
                .id(id)
                .relative()
                .h(px(32.))
                .px_3()
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .cursor_pointer()
                .child(self.label(label, TEXT, FONT_BODY)),
            self.rgb(if open { SURFACE } else { SIDEBAR }),
            self.rgb(SURFACE),
            0.,
        )
    }
    pub fn menu_option(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        shortcut: &'static str,
        enabled: bool,
        highlighted: bool,
    ) -> Control {
        let base = self.rgb(if highlighted { ACCENT_BG } else { BG });
        motion::background(
            div()
                .id(id)
                .w_full()
                .h(px(32.))
                .px_3()
                .rounded(px(CONTROL_RADIUS))
                .flex()
                .items_center()
                .gap_4()
                .opacity(if enabled { 1. } else { 0.4 })
                .when(enabled, |row| row.cursor_pointer())
                .child(self.label(label, TEXT, FONT_BODY).flex_1().min_w_0())
                .child(self.label(shortcut, MUTED, FONT_SMALL).flex_shrink_0()),
            base,
            if enabled { self.rgb(SURFACE) } else { base },
            0.,
        )
    }
}
