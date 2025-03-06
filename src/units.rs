//! Lengths as pipe makers write them: millimetres in most shops, inches
//! in the older English and American ones.

use std::fmt;

/// Millimetres in an inch.
pub const INCH: f64 = 25.4;

/// A length that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseLengthError(pub String);

impl fmt::Display for ParseLengthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot read {:?} as a length; write 155.5mm, 15.5cm, 6 1/8in or 6.125\"",
            self.0
        )
    }
}

impl std::error::Error for ParseLengthError {}

/// Reads a positive length and gives it in millimetres. A bare number is
/// millimetres. Inches may be written with a fraction, `6 1/8in`.
pub fn parse_mm(text: &str) -> Result<f64, ParseLengthError> {
    let s = text.trim();
    let bad = || ParseLengthError(s.to_string());
    let lower = s.to_ascii_lowercase();
    let (number, scale) = if let Some(n) = lower.strip_suffix("mm") {
        (n, 1.0)
    } else if let Some(n) = lower.strip_suffix("cm") {
        (n, 10.0)
    } else if let Some(n) = lower.strip_suffix("in") {
        (n, INCH)
    } else if let Some(n) = lower.strip_suffix('"') {
        (n, INCH)
    } else {
        (lower.as_str(), 1.0)
    };
    let number = number.trim();
    let value = match number.split_once(' ') {
        Some((whole, fraction)) if scale == INCH => {
            let whole: f64 = whole.parse().map_err(|_| bad())?;
            whole + fraction_of(fraction.trim()).ok_or_else(bad)?
        }
        Some(_) => return Err(bad()),
        None if number.contains('/') && scale == INCH => fraction_of(number).ok_or_else(bad)?,
        None => number.parse().map_err(|_| bad())?,
    };
    let mm = value * scale;
    if mm.is_finite() && mm > 0.0 && mm < 100_000.0 {
        Ok(mm)
    } else {
        Err(bad())
    }
}

fn fraction_of(text: &str) -> Option<f64> {
    let (n, d) = text.split_once('/')?;
    let n: u32 = n.trim().parse().ok()?;
    let d: u32 = d.trim().parse().ok()?;
    if d == 0 || n >= d {
        return None;
    }
    Some(f64::from(n) / f64::from(d))
}

/// A length in millimetres to one decimal place, the precision a pipe
/// maker marks out to.
pub fn mm(value: f64) -> String {
    format!("{value:.1}")
}
