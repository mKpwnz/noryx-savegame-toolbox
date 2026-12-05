//! Central semantic palette and control sizing for every consumer.
use crate::*;
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ControlSize {
    XSmall,
    Small,
    #[default]
    Default,
    Large,
    XLarge,
}
impl ControlSize {
    pub const ALL: [Self; 5] = [
        Self::XSmall,
        Self::Small,
        Self::Default,
        Self::Large,
        Self::XLarge,
    ];
    pub fn height(self) -> f32 {
        match self {
            Self::XSmall => 24.,
            Self::Small => 28.,
            Self::Default => 32.,
            Self::Large => 36.,
            Self::XLarge => 40.,
        }
    }
    pub fn horizontal_padding(self) -> f32 {
        match self {
            Self::XSmall => 8.,
            Self::Small => 10.,
            Self::Default => 12.,
            Self::Large => 14.,
            Self::XLarge => 16.,
        }
    }
    pub fn line_height(self) -> f32 {
        match self {
            Self::XSmall => 18.,
            Self::Small | Self::Default => 20.,
            Self::Large => 22.,
            Self::XLarge => 24.,
        }
    }
    pub fn font(self) -> f32 {
        match self {
            Self::XSmall => 13.,
            Self::Small | Self::Default => 14.,
            Self::Large => 15.,
            Self::XLarge => 16.,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::XSmall => "XS",
            Self::Small => "SM",
            Self::Default => "Normal",
            Self::Large => "LG",
            Self::XLarge => "XL",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Success,
    Warning,
    Danger,
    Info,
    Violet,
    Cyan,
    Ghost,
}
#[derive(Clone, Copy)]
pub struct PaletteEntry {
    pub variant: ButtonVariant,
    pub name: &'static str,
    pub dark: u32,
    pub light: u32,
    pub foreground: u32,
    pub light_foreground: u32,
}
impl PaletteEntry {
    /// Filled palette entries contain literal RGB values, not remappable Theme tokens.
    pub(crate) fn filled_colors(self, dark: bool) -> (gpui::Hsla, gpui::Hsla) {
        (
            gpui::rgb(if dark { self.dark } else { self.light }).into(),
            gpui::rgb(if dark {
                self.foreground
            } else {
                self.light_foreground
            })
            .into(),
        )
    }
}
pub const PALETTE: [PaletteEntry; 8] = [
    PaletteEntry {
        variant: ButtonVariant::Primary,
        name: "Primary",
        dark: 0x0792F1,
        light: 0x0675C1,
        foreground: 0x09090B,
        light_foreground: 0xFFFFFF,
    },
    PaletteEntry {
        variant: ButtonVariant::Secondary,
        name: "Secondary",
        dark: 0x303038,
        light: 0xE5E9F0,
        foreground: TEXT,
        light_foreground: 0xFFFFFF,
    },
    PaletteEntry {
        variant: ButtonVariant::Success,
        name: "Success",
        dark: 0x2BB673,
        light: 0x147D49,
        foreground: 0x09090B,
        light_foreground: 0xFFFFFF,
    },
    PaletteEntry {
        variant: ButtonVariant::Warning,
        name: "Warning",
        dark: 0xE9B949,
        light: 0xE9B949,
        foreground: 0x17171C,
        light_foreground: 0x17171C,
    },
    PaletteEntry {
        variant: ButtonVariant::Danger,
        name: "Alert",
        dark: 0xE45D70,
        light: 0xBD2844,
        foreground: 0x09090B,
        light_foreground: 0xFFFFFF,
    },
    PaletteEntry {
        variant: ButtonVariant::Info,
        name: "Info",
        dark: 0x58B8F8,
        light: 0x1673AD,
        foreground: 0x071B2D,
        light_foreground: 0xFFFFFF,
    },
    PaletteEntry {
        variant: ButtonVariant::Violet,
        name: "Violet",
        dark: 0xA78BFA,
        light: 0x7041C3,
        foreground: 0x17171C,
        light_foreground: 0xFFFFFF,
    },
    PaletteEntry {
        variant: ButtonVariant::Cyan,
        name: "Cyan",
        dark: 0x38C9CE,
        light: 0x087C84,
        foreground: 0x08262B,
        light_foreground: 0xFFFFFF,
    },
];
impl Theme {
    pub fn semantic(&self, variant: ButtonVariant) -> PaletteEntry {
        PALETTE
            .into_iter()
            .find(|entry| entry.variant == variant)
            .unwrap_or(PALETTE[1])
    }
}

impl Theme {
    /// A visible hover shift that preserves foreground contrast in either mode.
    pub fn hover_fill(self, fill: gpui::Hsla) -> gpui::Hsla {
        fill.blend(if self.dark {
            gpui::white().opacity(0.24)
        } else {
            gpui::black().opacity(0.18)
        })
    }
}
