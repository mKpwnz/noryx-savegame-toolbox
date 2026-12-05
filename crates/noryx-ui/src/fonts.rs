//! Central font profiles. Correct the baseline once at font registration so raw
//! GPUI text, core labels, catalog controls and editable text share the same metrics.
use anyhow::{Context, Result, ensure};
use gpui::App;
use std::borrow::Cow;

/// The optical baseline adjustment is measured in em, so it scales with text/DPI.
/// Negative values move visible glyphs up without changing line height or outlines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontProfile {
    pub family: &'static str,
    pub baseline_offset_em: f32,
}

// Geometric cap-band correction: (690 - (999 - 201)) / (2 * 1000) = -0.054 em.
// GPUI floors Windows/Linux glyph baselines to device pixels. A shared +0.036 em
// optical allowance (~0.5 px at the normal 14 px size) balances that raster loss,
// including regular editable text and semibold raw labels, without control offsets.
const EXO2_CAP_OFFSET_EM: f32 = -0.054;
const EXO2_RASTER_ALLOWANCE_EM: f32 = 0.036;
pub const EXO2: FontProfile = FontProfile {
    family: "Exo 2",
    baseline_offset_em: EXO2_CAP_OFFSET_EM + EXO2_RASTER_ALLOWANCE_EM,
};

pub const SYSTEM: FontProfile = FontProfile {
    family: if cfg!(windows) {
        "Segoe UI"
    } else {
        ".SystemUIFont"
    },
    baseline_offset_em: 0.,
};

/// Register a licensed TrueType font through its shared profile. The source bytes
/// remain unchanged; only the registered copy's line metrics/checksums are updated.
/// A system font is resolved by family and needs no registration.
pub fn register_font(profile: FontProfile, source: &[u8], cx: &App) -> Result<()> {
    let normalized = normalize(source, profile.baseline_offset_em)?;
    cx.text_system().add_fonts(vec![Cow::Owned(normalized)])
}

fn u16_at(data: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([data[at], data[at + 1]])
}
fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}
fn write_u32(data: &mut [u8], at: usize, value: u32) {
    data[at..at + 4].copy_from_slice(&value.to_be_bytes());
}
fn shift_i16(data: &mut [u8], at: usize, delta: i32) -> Result<()> {
    let current = i16::from_be_bytes([data[at], data[at + 1]]);
    let value = i16::try_from(i32::from(current) + delta).context("Font metric overflow")?;
    data[at..at + 2].copy_from_slice(&value.to_be_bytes());
    Ok(())
}
fn shift_u16(data: &mut [u8], at: usize, delta: i32) -> Result<()> {
    let value =
        u16::try_from(i32::from(u16_at(data, at)) + delta).context("Font metric overflow")?;
    data[at..at + 2].copy_from_slice(&value.to_be_bytes());
    Ok(())
}
fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

struct Table {
    tag: [u8; 4],
    directory: usize,
    start: usize,
    end: usize,
}
fn tables(source: &[u8]) -> Result<Vec<Table>> {
    ensure!(
        source.len() >= 12 && u32_at(source, 0) == 0x0001_0000,
        "Expected a standalone TrueType font"
    );
    let count = usize::from(u16_at(source, 4));
    ensure!(
        count > 0 && count <= 128 && 12 + count * 16 <= source.len(),
        "Invalid font table directory"
    );
    let mut result = Vec::with_capacity(count);
    for index in 0..count {
        let directory = 12 + index * 16;
        let start = u32_at(source, directory + 8) as usize;
        let end = start
            .checked_add(u32_at(source, directory + 12) as usize)
            .context("Font table range overflow")?;
        ensure!(
            start >= 12 + count * 16 && end <= source.len(),
            "Invalid font table range"
        );
        result.push(Table {
            tag: source[directory..directory + 4].try_into()?,
            directory,
            start,
            end,
        });
    }
    Ok(result)
}
fn table_start(tables: &[Table], tag: &[u8; 4], minimum: usize) -> Result<usize> {
    let table = tables
        .iter()
        .find(|table| &table.tag == tag)
        .context("Missing font metrics table")?;
    ensure!(
        table.end - table.start >= minimum,
        "Truncated font metrics table"
    );
    Ok(table.start)
}
fn normalize(source: &[u8], offset_em: f32) -> Result<Vec<u8>> {
    ensure!(
        offset_em.is_finite() && offset_em.abs() <= 0.25,
        "Invalid font baseline offset"
    );
    let tables = tables(source)?;
    let head = table_start(&tables, b"head", 54)?;
    let hhea = table_start(&tables, b"hhea", 36)?;
    let os2 = table_start(&tables, b"OS/2", 78)?;
    let units = u16_at(source, head + 18);
    ensure!((16..=16384).contains(&units), "Invalid font em size");
    let delta = (offset_em * f32::from(units)).round() as i32;
    let mut font = source.to_vec();
    // Move ascent and signed descent equally: their difference (line height)
    // stays identical. Windows unsigned descent has the opposite sign.
    for at in [hhea + 4, hhea + 6, os2 + 68, os2 + 70] {
        shift_i16(&mut font, at, delta)?;
    }
    shift_u16(&mut font, os2 + 74, delta)?;
    shift_u16(&mut font, os2 + 76, -delta)?;
    write_u32(&mut font, head + 8, 0);
    for table in &tables {
        let value = checksum(&font[table.start..table.end]);
        write_u32(&mut font, table.directory + 4, value);
    }
    let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&font));
    write_u32(&mut font, head + 8, adjustment);
    Ok(font)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCE: &[u8] = include_bytes!("../assets/fonts/Exo2.ttf");
    #[test]
    fn font_profile_moves_every_backend_baseline_without_changing_height_or_outlines() {
        let corrected = normalize(SOURCE, EXO2.baseline_offset_em).unwrap();
        let entries = tables(SOURCE).unwrap();
        let hhea = table_start(&entries, b"hhea", 36).unwrap();
        let os2 = table_start(&entries, b"OS/2", 78).unwrap();
        for (start, end) in [(hhea + 4, hhea + 6), (os2 + 68, os2 + 70)] {
            let metric = |data: &[u8], at| i32::from(i16::from_be_bytes([data[at], data[at + 1]]));
            assert_eq!(metric(&corrected, start) - metric(SOURCE, start), -18);
            assert_eq!(
                metric(&corrected, start) - metric(&corrected, end),
                metric(SOURCE, start) - metric(SOURCE, end)
            );
        }
        // A centered line's baseline is (line_height + ascent - descent) / 2.
        // Its cap-height center uses only the small shared raster allowance;
        // lowercase ink mass must not define the alignment band.
        let cap_height = i32::from(u16_at(SOURCE, os2 + 88));
        for (start, end) in [(hhea + 4, hhea + 6), (os2 + 68, os2 + 70)] {
            let metric = |at| i32::from(i16::from_be_bytes([corrected[at], corrected[at + 1]]));
            assert_eq!(
                metric(start) + metric(end),
                cap_height + 72,
                "Cap-height reference must retain only the 36-unit raster allowance"
            );
        }
        assert_eq!(
            u16_at(&corrected, os2 + 74) + u16_at(&corrected, os2 + 76),
            u16_at(SOURCE, os2 + 74) + u16_at(SOURCE, os2 + 76)
        );
        for entry in &entries {
            if ![b"head", b"hhea", b"OS/2"].contains(&&entry.tag) {
                assert_eq!(
                    &corrected[entry.start..entry.end],
                    &SOURCE[entry.start..entry.end],
                    "Outlines, spacing, names and variation tables must remain identical"
                );
            }
        }
        assert_eq!(checksum(&corrected), 0xB1B0_AFBA);
        assert_eq!(normalize(SOURCE, 0.).unwrap(), SOURCE);
    }
    #[test]
    fn malformed_fonts_and_invalid_offsets_are_rejected() {
        for source in [&[][..], &SOURCE[..11], &SOURCE[..256]] {
            assert!(normalize(source, -0.1).is_err());
        }
        for offset in [f32::NAN, f32::INFINITY, 0.26, -0.26] {
            assert!(normalize(SOURCE, offset).is_err());
        }
        let mut broken = SOURCE.to_vec();
        broken[20..24].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(normalize(&broken, -0.1).is_err());
    }
}
