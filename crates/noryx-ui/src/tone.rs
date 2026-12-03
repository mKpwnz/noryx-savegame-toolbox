use crate::*;
#[derive(Clone, Copy)]
pub enum Tone {
    Neutral,
    Primary,
    Success,
    Warning,
    Removal,
}

impl Tone {
    pub fn colors(self) -> (u32, u32) {
        match self {
            Self::Neutral => (0x2C2C32, MUTED),
            Self::Primary => (ACCENT, 0xFFFFFF),
            Self::Success => (0x06351D, 0x5BEBA3),
            Self::Warning => (0x352700, 0xFFDB7E),
            Self::Removal => (0x400706, 0xF59290),
        }
    }
}
