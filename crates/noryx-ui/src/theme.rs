use crate::*;
use gpui::{prelude::*, *};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Blue,
    Lime,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Typography {
    #[default]
    Exo2,
    System,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub dark: bool,
    pub accent: Accent,
    pub typography: Typography,
}
impl Global for Theme {}

impl Theme {
    pub fn new(dark: bool, accent: Accent) -> Self {
        Self {
            dark,
            accent,
            typography: Typography::Exo2,
        }
    }
    pub fn with_typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn font_family(self) -> &'static str {
        match self.typography {
            Typography::Exo2 => "Exo 2",
            Typography::System => {
                if cfg!(windows) {
                    "Segoe UI"
                } else {
                    ".SystemUIFont"
                }
            }
        }
    }
    pub fn get(cx: &App) -> Self {
        cx.try_global::<Self>()
            .copied()
            .unwrap_or(Self::new(true, Accent::Blue))
    }
    pub fn canvas(self) -> u32 {
        if self.dark { 0x09090B } else { 0xECEEF3 }
    }
    pub fn foreground(self) -> u32 {
        if self.dark { 0xE7E9EF } else { 0x20242C }
    }
    pub fn input(self) -> u32 {
        if self.dark { 0x1C1C21 } else { 0xFFFFFF }
    }
    pub fn resolve(self, token: u32) -> u32 {
        if self.accent == Accent::Lime {
            match token {
                0x1FA0F8 => return 0xB6FF59,
                0x066CB2 => return 0x3F7B00,
                ACCENT => return if self.dark { 0xA1FB1A } else { 0x3E7E00 },
                ACCENT_TEXT => return if self.dark { 0xB6FF59 } else { 0x356A00 },
                ACCENT_BG => return if self.dark { 0x23360D } else { 0xE9F7D8 },
                _ => {}
            }
        }
        if self.dark {
            match token {
                BG => 0x121215,
                SIDEBAR => self.canvas(),
                SURFACE => 0x1C1C21,
                BORDER => 0x303038,
                TEXT => self.foreground(),
                MUTED => 0xA6ACB9,
                0x2C2C32 => 0x27272E,
                0x26272F | 0x30313B => 0x28282F,
                0x535566 => 0x777F90,
                ACCENT_BG => 0x08283F,
                0x06351D | 0x042113 => 0x0F3021,
                0x400706 | 0x290404 => 0x371D24,
                0x352700 => 0x493D24,
                0x5BEBA3 => 0x8DE4B3,
                0xF59290 => 0xFFB4BA,
                _ => token,
            }
        } else {
            match token {
                BG => 0xFFFFFF,
                SIDEBAR => self.canvas(),
                SURFACE => 0xF2F4F8,
                BORDER => 0xD4D9E3,
                TEXT => self.foreground(),
                MUTED => 0x556173,
                0x2C2C32 => 0xE5E9F0,
                0x26272F | 0x30313B => 0xE7ECF4,
                0x535566 => 0x8B93A2,
                ACCENT => 0x0675C1,
                ACCENT_TEXT => 0x0566A9,
                ACCENT_BG => 0xDEEFFB,
                0x06351D | 0x042113 => 0xDDF2E5,
                0x5BEBA3 => 0x17643A,
                0x400706 | 0x290404 => 0xFBE2E6,
                0xF59290 => 0xA2293A,
                0x352700 => 0xFFF0CB,
                0xFFDB7E => 0x775600,
                _ => token,
            }
        }
    }
    pub fn color(self, token: u32) -> Hsla {
        let value = self.resolve(token);
        if value > 0xFFFFFF {
            rgba(value).into()
        } else {
            gpui::rgb(value).into()
        }
    }
    pub fn rgb(self, token: u32) -> Hsla {
        self.color(token)
    }
}

impl Theme {
    pub fn label(&self, text: impl Into<SharedString>, color: u32, size: f32) -> Div {
        let ui = *self;
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .text_size(px(size))
            .text_color(ui.color(color))
            .child(crate::text::LabelText(text.into()))
    }
}

impl Theme {
    pub fn button(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        primary: bool,
        enabled: bool,
    ) -> Control {
        let ui = *self;
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .px_4()
            .h(px(CONTROL_HEIGHT))
            .rounded(px(4.))
            .text_size(px(FONT_BODY))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(ui.rgb(if primary && enabled { ACCENT } else { SURFACE }))
            .text_color(ui.rgb(if primary && enabled {
                if ui.dark { SIDEBAR } else { 0xFFFFFF }
            } else if enabled {
                TEXT
            } else {
                0x535566
            }))
            .border_1()
            .border_color(ui.rgb(if primary && enabled { ACCENT } else { BORDER }))
            .when(enabled, |b| b.cursor_pointer())
            .child(text.into())
            .map(|element| {
                let base = ui.rgb(if primary && enabled { ACCENT } else { SURFACE });
                let hover = if !enabled {
                    base
                } else {
                    ui.rgb(if primary {
                        if ui.dark { 0x1FA0F8 } else { 0x066CB2 }
                    } else {
                        0x30313B
                    })
                };
                motion::background(element, base, hover, 1.)
            })
    }
}

impl Theme {
    pub fn badge(&self, text: impl Into<SharedString>, accent: bool) -> Div {
        let ui = *self;
        div()
            .px_2()
            .py_1()
            .rounded(px(4.))
            .text_size(px(FONT_SMALL))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(ui.rgb(if accent { ACCENT_BG } else { 0x2C2C32 }))
            .text_color(ui.color(if accent { ACCENT_TEXT } else { MUTED }))
            .child(text.into())
    }
}
