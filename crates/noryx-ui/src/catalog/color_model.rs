//! Validated color conversion independent of any UI or platform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
#[derive(Clone, Copy)]
pub enum Format {
    Hex,
    Rgb,
    Hsl,
}
impl Color {
    pub fn from_hex(text: &str) -> anyhow::Result<Self> {
        let source = text.trim().trim_start_matches('#');
        anyhow::ensure!(
            source.is_ascii() && [3, 4, 6, 8].contains(&source.len()),
            "Use #RGB, #RRGGBB or #RRGGBBAA"
        );
        let source = if source.len() <= 4 {
            source.chars().flat_map(|ch| [ch, ch]).collect::<String>()
        } else {
            source.to_owned()
        };
        let mut bytes = [0_u8, 0, 0, 255];
        for (index, chunk) in source.as_bytes().chunks(2).enumerate() {
            bytes[index] = u8::from_str_radix(std::str::from_utf8(chunk)?, 16)?;
        }
        Ok(Self {
            r: bytes[0] as f32 / 255.,
            g: bytes[1] as f32 / 255.,
            b: bytes[2] as f32 / 255.,
            a: bytes[3] as f32 / 255.,
        })
    }
    pub fn parse(format: Format, text: &str) -> anyhow::Result<Self> {
        if matches!(format, Format::Hex) {
            return Self::from_hex(text);
        }
        anyhow::ensure!(text.len() <= 128, "Color input is too long");
        let values = text
            .split([',', ' '])
            .filter(|v| !v.is_empty())
            .map(|v| v.trim_end_matches('%').parse::<f32>())
            .collect::<Result<Vec<_>, _>>()?;
        anyhow::ensure!(
            [3, 4].contains(&values.len()) && values.iter().all(|v| v.is_finite()),
            "Enter three numeric color components and optional alpha"
        );
        let a = values.get(3).copied().unwrap_or(1.);
        anyhow::ensure!((0. ..=1.).contains(&a), "Alpha must be 0–1");
        match format {
            Format::Rgb => {
                anyhow::ensure!(
                    values[..3].iter().all(|v| (0. ..=255.).contains(v)),
                    "RGB must be 0–255"
                );
                Ok(Self {
                    r: values[0] / 255.,
                    g: values[1] / 255.,
                    b: values[2] / 255.,
                    a,
                })
            }
            Format::Hsl => {
                anyhow::ensure!(
                    (0. ..=360.).contains(&values[0])
                        && values[1..3].iter().all(|v| (0. ..=100.).contains(v)),
                    "HSL: hue 0–360, saturation/lightness 0–100"
                );
                let l = values[2] / 100.;
                let s = values[1] / 100.;
                let v = l + s * l.min(1. - l);
                let sv = if v > 0. { 2. * (1. - l / v) } else { 0. };
                Ok(Self::hsv(values[0] / 360., sv, v, a))
            }
            Format::Hex => unreachable!(),
        }
    }
    pub fn hsv(h: f32, s: f32, v: f32, a: f32) -> Self {
        let h = h.rem_euclid(1.) * 6.;
        let i = h.floor() as u8;
        let f = h - i as f32;
        let p = v * (1. - s);
        let q = v * (1. - s * f);
        let t = v * (1. - s * (1. - f));
        let (r, g, b) = match i {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        };
        Self {
            r: r.clamp(0., 1.),
            g: g.clamp(0., 1.),
            b: b.clamp(0., 1.),
            a: a.clamp(0., 1.),
        }
    }
    pub fn to_hsv(self) -> [f32; 3] {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let delta = max - min;
        let hue = if delta <= f32::EPSILON {
            0.
        } else if max == self.r {
            ((self.g - self.b) / delta).rem_euclid(6.)
        } else if max == self.g {
            (self.b - self.r) / delta + 2.
        } else {
            (self.r - self.g) / delta + 4.
        };
        [hue / 6., if max == 0. { 0. } else { delta / max }, max]
    }
    pub fn format(self, format: Format) -> String {
        match format {
            Format::Hex => {
                let base = format!(
                    "#{:02X}{:02X}{:02X}",
                    (self.r * 255.).round() as u8,
                    (self.g * 255.).round() as u8,
                    (self.b * 255.).round() as u8
                );
                if self.a < 0.999 {
                    format!("{base}{:02X}", (self.a * 255.).round() as u8)
                } else {
                    base
                }
            }
            Format::Rgb => format!(
                "{:.0}, {:.0}, {:.0}, {:.3}",
                self.r * 255.,
                self.g * 255.,
                self.b * 255.,
                self.a
            ),
            Format::Hsl => {
                let [h, s, v] = self.to_hsv();
                let l = v * (1. - s / 2.);
                let sl = if l == 0. || l == 1. {
                    0.
                } else {
                    (v - l) / l.min(1. - l)
                };
                format!(
                    "{:.2}, {:.2}%, {:.2}%, {:.3}",
                    h * 360.,
                    sl * 100.,
                    l * 100.,
                    self.a
                )
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_round_trip_extremes_and_nontrivial_colors() {
        for hex in ["#0792F1", "#000000", "#FFFFFF", "#FA35127F", "#38C9CE"] {
            let color = Color::from_hex(hex).unwrap();
            for format in [Format::Hex, Format::Rgb, Format::Hsl] {
                let restored = Color::parse(format, &color.format(format)).unwrap();
                assert!(
                    (restored.r - color.r).abs() < 0.005
                        && (restored.g - color.g).abs() < 0.005
                        && (restored.b - color.b).abs() < 0.005
                );
            }
        }
    }
    #[test]
    fn invalid_input_is_rejected() {
        for text in ["#badhex", "#12345", "💚"] {
            assert!(Color::from_hex(text).is_err());
        }
        assert!(Color::parse(Format::Rgb, "NaN, 0, 0").is_err());
        assert!(Color::parse(Format::Hsl, "400, 50%, 50%").is_err());
    }
}
