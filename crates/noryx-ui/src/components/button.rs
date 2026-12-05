//! Shared button renderer; Theme convenience API is unchanged.
use crate::*;
use gpui::{prelude::*, *};

impl Theme {
    pub fn refresh_button(&self, id: &'static str, enabled: bool) -> Control {
        div()
            .id(id)
            .size(px(32.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .bg(self.rgb(SURFACE))
            .opacity(if enabled { 1. } else { 0.45 })
            .when(enabled, |button| button.cursor_pointer())
            .map(|element| {
                motion::background(
                    element,
                    self.rgb(SURFACE),
                    self.rgb(if enabled { 0x26272F } else { SURFACE }),
                    0.,
                )
            })
            .child(
                svg()
                    .path("refresh.svg")
                    .size(px(16.))
                    .text_color(self.rgb(TEXT)),
            )
    }
    pub fn action(&self, id: String, text: &str, tone: Tone, enabled: bool) -> Control {
        let ui = *self;
        let (background, foreground) = tone.colors();
        div()
            .id(SharedString::from(id))
            .h(px(CONTROL_HEIGHT))
            .px_3()
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(FONT_BODY))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(ui.rgb(background))
            .text_color(ui.color(if matches!(tone, Tone::Primary) && ui.dark {
                SIDEBAR
            } else {
                foreground
            }))
            .when(enabled, |button| button.cursor_pointer())
            .map(|element| {
                let base = ui.rgb(background);
                motion::background(
                    element,
                    base,
                    if enabled {
                        base.blend(ui.rgb(TEXT).opacity(0.08))
                    } else {
                        base
                    },
                    0.,
                )
            })
            .child(SharedString::from(text.to_owned()))
    }
    pub fn button(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        primary: bool,
        enabled: bool,
    ) -> Control {
        self.button_variant(
            id,
            text,
            if primary {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            ControlSize::Default,
            enabled,
        )
    }
    pub fn button_variant(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        variant: ButtonVariant,
        size: ControlSize,
        enabled: bool,
    ) -> Control {
        let entry = self.semantic(variant);
        let (palette_fill, palette_foreground) = entry.filled_colors(self.dark);
        let neutral = matches!(variant, ButtonVariant::Secondary | ButtonVariant::Ghost);
        let fill = if !enabled || neutral {
            self.rgb(SURFACE)
        } else {
            palette_fill
        };
        let text_color = if !enabled {
            self.rgb(MUTED).opacity(0.65)
        } else if neutral {
            self.rgb(TEXT)
        } else {
            palette_foreground
        };
        let hover = if enabled {
            if neutral {
                self.rgb(0x30313B)
            } else {
                self.hover_fill(fill)
            }
        } else {
            fill
        };
        motion::background(
            div()
                .id(id)
                .flex_none()
                .map(|mut view| {
                    view.style().align_self = Some(gpui::AlignSelf::FlexStart);
                    view
                })
                .h(px(size.height()))
                .px(px(size.horizontal_padding()))
                .rounded(px(CONTROL_RADIUS))
                .border_1()
                .border_color(if neutral || !enabled {
                    self.rgb(BORDER)
                } else {
                    fill
                })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(size.font()))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_color)
                .when(enabled, |view| view.cursor_pointer())
                .child(text.into()),
            fill,
            hover,
            1.,
        )
        .enabled(enabled)
    }
}
