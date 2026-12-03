//! Shared NORYX GPUI components. No game, save, network or filesystem-discovery APIs.
mod assets;
mod cards;
pub use cards::{EntryCard, EntryKind};
pub mod header;
pub mod input;
pub mod motion;
pub mod scroll;
pub mod shell;
mod switch;
pub mod text;
mod theme;
pub mod tokens;
mod tone;
mod widgets;
pub use assets::Assets;
use gpui::{prelude::*, *};
pub use motion::Control;
pub use theme::{Accent, Theme, Typography};
pub use tokens::*;
pub use tone::Tone;
pub const FONT_LICENSE: &str = include_str!("../assets/fonts/OFL.txt");
pub fn install_fonts(cx: &App) -> anyhow::Result<()> {
    cx.text_system()
        .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
            "../assets/fonts/Exo2.ttf"
        ))])
}

#[cfg(windows)]
#[path = "window_windows.rs"]
pub mod window;
#[cfg(not(windows))]
#[path = "window_desktop.rs"]
pub mod window;

#[cfg(all(test, target_os = "linux"))]
mod card_regression;

#[cfg(windows)]
#[path = "capture_windows.rs"]
pub mod capture;
