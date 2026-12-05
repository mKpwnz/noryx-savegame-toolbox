//! Shared column renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn column(&self, width: f32, id: &'static str) -> Stateful<Div> {
        div()
            .id(id)
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_2()
    }
}
