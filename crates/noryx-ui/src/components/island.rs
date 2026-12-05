//! Shared island renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn island(&self) -> Div {
        div()
            .flex_shrink_0()
            .rounded(px(8.))
            .bg(self.rgb(BG))
            .overflow_hidden()
    }
}
