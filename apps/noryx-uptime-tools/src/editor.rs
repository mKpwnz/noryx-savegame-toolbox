//! A narrowly scoped editor. Never changes scenario state or equipment.
use anyhow::{Context, Result, ensure};
pub const UNITS: i64 = 100_000_000;
pub fn validate_amount(value: i64) -> Result<()> {
    ensure!(
        value.unsigned_abs() <= 1_000_000_000 * UNITS as u64,
        "Balance must be between -1 and +1 billion USD"
    );
    Ok(())
}
pub fn parse_amount(text: &str) -> Result<i64> {
    let text = text.trim();
    ensure!(
        !text.is_empty() && text.len() <= 24,
        "Enter a balance in USD"
    );
    let negative = text.starts_with('-');
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    ensure!(
        !whole.is_empty()
            && whole.bytes().all(|c| c.is_ascii_digit())
            && fraction.len() <= 8
            && fraction.bytes().all(|c| c.is_ascii_digit()),
        "Use digits and up to eight decimals, for example 125000.25"
    );
    let dollars: i64 = whole.parse().context("Invalid dollar amount")?;
    let minor: i64 = format!("{fraction:0<8}").parse()?;
    let absolute = dollars
        .checked_mul(UNITS)
        .and_then(|v| v.checked_add(minor))
        .context("Balance is too large")?;
    let amount = if negative { -absolute } else { absolute };
    validate_amount(amount)?;
    Ok(amount)
}
pub fn display_amount(amount: i64) -> String {
    let value = amount.unsigned_abs();
    let mut result = format!(
        "{}{}.{:08}",
        if amount < 0 { "-" } else { "" },
        value / UNITS as u64,
        value % UNITS as u64
    );
    for _ in 0..6 {
        if result.ends_with('0') {
            result.pop();
        } else {
            break;
        }
    }
    result
}
pub fn title(text: &str) -> Result<String> {
    let value = text.trim();
    ensure!(
        !value.is_empty() && value.chars().count() <= 160 && !value.chars().any(char::is_control),
        "Enter a snapshot title of 1–160 characters"
    );
    Ok(value.into())
}
#[cfg(test)]
pub(crate) mod tests;

pub mod probe;
