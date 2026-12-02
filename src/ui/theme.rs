//! Shared, context-owned appearance and persisted desktop preferences.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

impl Mode {
    pub fn dark(self, appearance: WindowAppearance) -> bool {
        match self {
            Self::Dark => true,
            Self::Light => false,
            Self::System => matches!(
                appearance,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub(super) struct Preferences {
    pub appearance: Mode,
    pub avatars: bool,
    pub savegames_width: f32,
    pub snapshots_width: f32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            appearance: Mode::System,
            avatars: true,
            savegames_width: 300.,
            snapshots_width: 300.,
        }
    }
}

impl Preferences {
    fn path() -> Option<PathBuf> {
        crate::avatars::cache_directory().map(|directory| directory.with_file_name("settings.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|path| crate::save::bounded_read(&path, 65536).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let path =
            Self::path().ok_or_else(|| anyhow::anyhow!("Local settings directory unavailable"))?;
        let directory = path
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Settings directory missing"))?;
        std::fs::create_dir_all(directory)?;
        crate::save::regular_path(directory)?;
        let temporary = directory.join(format!("settings-{}.tmp", uuid::Uuid::new_v4()));
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(&serde_json::to_vec_pretty(self)?)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(temporary, path)?;
        Ok(())
    }

    pub fn widths(&self, viewport: f32) -> (f32, f32) {
        let clean = |value: f32| {
            if value.is_finite() {
                value.clamp(220., 460.)
            } else {
                300.
            }
        };
        let first = clean(self.savegames_width);
        let second = clean(self.snapshots_width);
        let budget = (viewport - 552.).max(440.);
        let excess = (first + second - budget).max(0.);
        let first = (first - excess * 0.5).clamp(220., budget - 220.);
        let second = second.min((budget - first).max(220.));
        (first, second)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ui {
    pub dark: bool,
}
impl Global for Ui {}

impl Ui {
    pub fn get(cx: &App) -> Self {
        cx.try_global::<Self>()
            .copied()
            .unwrap_or(Self { dark: true })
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

impl Ui {
    pub(super) fn label(&self, text: impl Into<SharedString>, color: u32, size: f32) -> Div {
        let ui = *self;
        div()
            .text_size(px(size))
            .text_color(ui.color(color))
            .child(text.into())
    }
}

impl Ui {
    pub(super) fn button(
        &self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        primary: bool,
        enabled: bool,
    ) -> Stateful<Div> {
        let ui = *self;
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .px_4()
            .h(px(CONTROL_HEIGHT))
            .rounded(px(4.))
            .text_size(px(13.))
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
            .when(enabled, |b| {
                b.cursor_pointer().hover(|s| {
                    s.bg(ui.rgb(if primary {
                        if ui.dark { 0x1FA0F8 } else { 0x066CB2 }
                    } else {
                        0x30313B
                    }))
                })
            })
            .child(text.into())
    }
}

impl Ui {
    pub(super) fn badge(&self, text: impl Into<SharedString>, accent: bool) -> Div {
        let ui = *self;
        div()
            .px_2()
            .py_1()
            .rounded(px(4.))
            .text_size(px(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .bg(ui.rgb(if accent { ACCENT_BG } else { 0x2C2C32 }))
            .text_color(ui.color(if accent { ACCENT_TEXT } else { MUTED }))
            .child(text.into())
    }
}

#[cfg(test)]
mod tests {
    use super::{Mode, Preferences, Ui, WindowAppearance};
    use crate::ui::{ACCENT, BG, BORDER, MUTED, SIDEBAR, SURFACE};

    fn luminance(value: u32) -> f64 {
        [16, 8, 0]
            .into_iter()
            .zip([0.2126, 0.7152, 0.0722])
            .map(|(shift, weight)| {
                let channel = ((value >> shift) & 255) as f64 / 255.;
                let linear = if channel <= 0.04045 {
                    channel / 12.92
                } else {
                    ((channel + 0.055) / 1.055).powf(2.4)
                };
                linear * weight
            })
            .sum()
    }

    #[test]
    fn small_mod_text_and_statuses_retain_readable_contrast_in_both_modes() {
        for dark in [true, false] {
            let ui = Ui { dark };
            for (foreground, background) in [
                (MUTED, BG),
                (MUTED, SURFACE),
                (MUTED, 0x2C2C32),
                (0x5BEBA3, 0x042113),
                (0xF59290, 0x290404),
                (0xFFDB7E, 0x352700),
                (if dark { SIDEBAR } else { 0xFFFFFF }, ACCENT),
            ] {
                let a = luminance(ui.resolve(foreground));
                let b = luminance(ui.resolve(background));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(
                    ratio >= 4.5,
                    "Insufficient contrast: {foreground:X}/{background:X} dark={dark}: {ratio}"
                );
            }
            assert_ne!(ui.resolve(BORDER), ui.resolve(BG));
        }
    }

    #[test]
    fn system_mode_tracks_appearance_and_explicit_modes_override_it() {
        assert!(Mode::System.dark(WindowAppearance::Dark));
        assert!(!Mode::System.dark(WindowAppearance::Light));
        assert!(!Mode::Light.dark(WindowAppearance::Dark));
        assert!(Mode::Dark.dark(WindowAppearance::Light));
    }

    #[test]
    fn panel_widths_reject_invalid_values_and_reserve_content_space() {
        let mut preferences = Preferences {
            savegames_width: f32::NAN,
            snapshots_width: 900.,
            ..Default::default()
        };
        let (first, second) = preferences.widths(1120.);
        assert!(first >= 220. && second >= 220. && first + second <= 568.);
        preferences.savegames_width = -100.;
        assert_eq!(preferences.widths(1800.).0, 220.);
    }
}
