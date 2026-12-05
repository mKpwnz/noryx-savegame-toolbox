//! Shared NORYX GPUI components. No game, save, network or filesystem-discovery APIs.
mod assets;
pub mod badge;
#[cfg(feature = "catalog")]
pub mod catalog;
pub mod fonts;
pub mod header;
pub mod icons;
pub mod input;
pub mod markdown;
pub mod motion;
pub mod placement;
pub mod scroll;
pub mod shell;
pub mod sidebar;
mod switch;
pub mod tasks;
pub mod text;
pub use tasks::{TaskItem, TaskList, TaskStatus};
mod components;
mod status_bar;
mod theme;
pub mod tokens;
mod tone;
pub mod tooltip;
pub use assets::Assets;
pub use badge::{Badge, BadgeVariant};
use gpui::{prelude::*, *};
pub use motion::Control;
pub use status_bar::{STATUS_BAR_HEIGHT, STATUS_ITEM_HEIGHT, StatusTone};
pub use theme::{Accent, Theme, Typography};
pub use tokens::*;
pub use tone::Tone;
pub const FONT_LICENSE: &str = include_str!("../assets/fonts/OFL.txt");
pub fn install_fonts(cx: &App) -> anyhow::Result<()> {
    fonts::register_font(fonts::EXO2, include_bytes!("../assets/fonts/Exo2.ttf"), cx)
}

#[cfg(windows)]
#[path = "window_windows.rs"]
pub mod window;
#[cfg(not(windows))]
#[path = "window_desktop.rs"]
pub mod window;

#[cfg(windows)]
#[path = "capture_windows.rs"]
pub mod capture;

mod palette;
pub use palette::{ButtonVariant, ControlSize, PALETTE, PaletteEntry};
