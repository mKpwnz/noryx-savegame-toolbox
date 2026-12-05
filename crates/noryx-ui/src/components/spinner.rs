//! Shared spinner renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};
use std::time::Duration;

impl Theme {
    pub fn spinner(&self) -> Div {
        let ui = *self;
        let spinner = svg()
            .path("spinner.svg")
            .size(px(24.))
            .text_color(ui.rgb(ACCENT))
            .with_animation(
                "loading-spinner",
                Animation::new(Duration::from_secs(1)).repeat(),
                |icon, phase| icon.with_transformation(Transformation::rotate(percentage(phase))),
            );
        div().size(px(24.)).child(spinner)
    }
}
