//! Pipe scales: how wide each pipe of a rank is.
//!
//! Wide pipes sound fluty and narrow ones stringy, so a scale is the most
//! important single decision about a flue stop. Diameters shrink up the
//! compass more slowly than lengths do, or the treble would starve; the
//! rate is given by the pipe on which the diameter has halved. Töpfer's
//! normal scale halves on the seventeenth pipe from an 8 foot C of
//! 155.5 mm, and other scales are often given as so many half tones wider
//! or narrower than it: a +2 scale gives each pipe the diameter the
//! normal scale gives the pipe two semitones lower.

use std::fmt;
use std::str::FromStr;

use crate::footage::Footage;
use crate::units::{parse_mm, ParseLengthError};

/// The diameter of the 8 foot C in Töpfer's normal scale, in mm.
pub const NORMAL_C: f64 = 155.5;
/// The pipe on which the normal scale halves, counting C as the first.
pub const NORMAL_HALVING: f64 = 17.0;

/// How a rank's diameters are found.
#[derive(Debug, Clone, PartialEq)]
pub enum Scale {
    /// The normal scale moved by this many half tones; positive is wider.
    Normal { half_tones: f64 },
    /// A diameter for the rank's own bottom C, halving on the given pipe.
    Halving { bottom: f64, halves_on: f64 },
}

/// The diameter the normal scale gives a pipe sounding `position`
/// semitones above the 8 foot C.
pub fn normal_diameter(position: f64) -> f64 {
    NORMAL_C * 2f64.powf(-position / (NORMAL_HALVING - 1.0))
}

/// Where a pipe sounds, in semitones above the 8 foot C, for key `key`
/// counted from the rank's bottom C.
pub fn position(footage: Footage, key: i32) -> f64 {
    f64::from(key) + footage.semitones()
}

/// The half tones by which `diameter` is wider (positive) or narrower than
/// the normal scale for a pipe at `position`.
pub fn half_tones_against_normal(position: f64, diameter: f64) -> f64 {
    position + (NORMAL_HALVING - 1.0) * (diameter / NORMAL_C).log2()
}

impl Scale {
    /// The normal scale itself.
    pub fn normal() -> Scale {
        Scale::Normal { half_tones: 0.0 }
    }

    /// The diameter in mm of the pipe for key `key` (0 for the bottom C)
    /// of a rank of `footage`.
    pub fn diameter(&self, footage: Footage, key: i32) -> f64 {
        match *self {
            Scale::Normal { half_tones } => normal_diameter(position(footage, key) - half_tones),
            Scale::Halving { bottom, halves_on } => {
                bottom * 2f64.powf(-f64::from(key) / (halves_on - 1.0))
            }
        }
    }
}

impl fmt::Display for Scale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Scale::Normal { half_tones } if half_tones == 0.0 => write!(f, "normal"),
            Scale::Normal { half_tones } => write!(f, "normal {half_tones:+} HT"),
            Scale::Halving { bottom, halves_on } => {
                write!(f, "{bottom}mm halving on {halves_on}")
            }
        }
    }
}

/// Why a scale could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum ParseScaleError {
    Malformed(String),
    Length(ParseLengthError),
    Halving(f64),
}

impl fmt::Display for ParseScaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseScaleError::Malformed(s) => write!(
                f,
                "cannot read {s:?} as a scale; write normal, normal +2, -1.5 HT \
                 or 148mm halving on 17"
            ),
            ParseScaleError::Length(e) => e.fmt(f),
            ParseScaleError::Halving(n) => write!(
                f,
                "a scale must halve somewhere from the 9th to the 30th pipe, not the {n}th"
            ),
        }
    }
}

impl std::error::Error for ParseScaleError {}

impl FromStr for Scale {
    type Err = ParseScaleError;

    /// Reads `normal`, `normal +2`, `+2 HT`, `-1.5ht` or a diameter with
    /// its halving, `148mm halving on 17` or `5 7/8in halving 18`.
    fn from_str(text: &str) -> Result<Scale, ParseScaleError> {
        let s = text.trim();
        let lower = s.to_ascii_lowercase();
        let bad = || ParseScaleError::Malformed(s.to_string());
        if let Some((diameter, halving)) = lower.split_once("halving") {
            let bottom = parse_mm(diameter).map_err(ParseScaleError::Length)?;
            let n = halving.trim();
            let n = n.strip_prefix("on").unwrap_or(n).trim();
            let halves_on: f64 = n.parse().map_err(|_| bad())?;
            if !(9.0..=30.0).contains(&halves_on) {
                return Err(ParseScaleError::Halving(halves_on));
            }
            return Ok(Scale::Halving { bottom, halves_on });
        }
        let rest = lower.strip_prefix("normal").unwrap_or(&lower).trim();
        let rest = rest.strip_suffix("ht").unwrap_or(rest).trim();
        if rest.is_empty() {
            return if lower.starts_with("normal") {
                Ok(Scale::normal())
            } else {
                Err(bad())
            };
        }
        let half_tones: f64 = rest.parse().map_err(|_| bad())?;
        if !half_tones.is_finite() || half_tones.abs() > 24.0 {
            return Err(bad());
        }
        Ok(Scale::Normal { half_tones })
    }
}
