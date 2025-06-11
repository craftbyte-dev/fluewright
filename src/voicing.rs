//! The mouth of a flue pipe: how wide it is, how high it is cut up, and
//! whether the jet from the flue will drive the pipe at its fundamental.
//!
//! The mouth width is a part of the circumference, a quarter for a
//! principal and less for a string. The cut-up, the height from lower to
//! upper lip, is a part of the mouth width. Ising's number ties the
//! cut-up to the wind pressure, the flue and the pitch: a pipe speaks
//! fully on its fundamental when it is near 2, tends to overblow above 3
//! and speaks slowly and softly below about 1.5.

use std::f64::consts::PI;
use std::fmt;

use crate::wind::{jet_speed, Pressure};

/// The flue as a part of the mouth width when nothing else is said.
pub const DEFAULT_FLUE: f64 = 0.01;

/// The Ising number at which a pipe speaks normally.
pub const NORMAL_ISING: f64 = 2.0;

/// Reads a part, written as a fraction (`1/4`, `2/9`) or a decimal
/// (`0.25`), between zero and one.
pub fn parse_part(text: &str) -> Result<f64, ParsePartError> {
    let s = text.trim();
    let bad = || ParsePartError(s.to_string());
    let value = match s.split_once('/') {
        Some((n, d)) => {
            let n: f64 = n.trim().parse().map_err(|_| bad())?;
            let d: f64 = d.trim().parse().map_err(|_| bad())?;
            n / d
        }
        None => s.parse().map_err(|_| bad())?,
    };
    if value.is_finite() && value > 0.0 && value < 1.0 {
        Ok(value)
    } else {
        Err(bad())
    }
}

/// A part that could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot read {0:?} as a part; write a fraction such as 1/4 or 2/9")]
pub struct ParsePartError(pub String);

/// The last key a grade runs to, counted from the keyboard C: g'''.
pub const GRADE_TOP: i32 = 55;

/// A proportion that changes from the bass to the treble. Voicers cut
/// the bass of a rank higher and its treble lower, so a single part of
/// the mouth width cannot keep Ising's number steady across the compass.
/// The value runs in a straight line from the keyboard C to g''' and
/// holds beyond them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grade {
    pub bass: f64,
    pub treble: f64,
}

impl Grade {
    /// The same value all the way up.
    pub const fn flat(value: f64) -> Grade {
        Grade {
            bass: value,
            treble: value,
        }
    }

    /// The value at `key`, counted from the keyboard C.
    pub fn at(&self, key: i32) -> f64 {
        let t = (f64::from(key) / f64::from(GRADE_TOP)).clamp(0.0, 1.0);
        self.bass + (self.treble - self.bass) * t
    }

    pub fn is_flat(&self) -> bool {
        self.bass == self.treble
    }

    /// The larger of the two ends.
    pub fn most(&self) -> f64 {
        self.bass.max(self.treble)
    }
}

impl fmt::Display for Grade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_flat() {
            write!(f, "{:.3}", self.bass)
        } else {
            write!(f, "{:.3} to {:.3}", self.bass, self.treble)
        }
    }
}

/// Reads a part, or two written `1/3 to 1/5` for a grade from bass to
/// treble.
pub fn parse_grade(text: &str) -> Result<Grade, ParsePartError> {
    match text.split_once(" to ") {
        Some((bass, treble)) => Ok(Grade {
            bass: parse_part(bass)?,
            treble: parse_part(treble)?,
        }),
        None => parse_part(text).map(Grade::flat),
    }
}

/// The proportions of a mouth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mouth {
    /// Mouth width as a part of the circumference.
    pub width: f64,
    /// Cut-up as a part of the mouth width.
    pub cut_up: Grade,
    /// The flue, the slit the wind leaves by, as a part of the mouth
    /// width: about a hundredth in most flue work.
    pub flue: Grade,
}

impl Default for Mouth {
    /// A quarter mouth cut up a quarter with a flue of a hundredth: a
    /// plain principal.
    fn default() -> Mouth {
        Mouth {
            width: 0.25,
            cut_up: Grade::flat(0.25),
            flue: Grade::flat(DEFAULT_FLUE),
        }
    }
}

impl Mouth {
    /// The mouth width in mm of a pipe of `diameter`.
    pub fn width_mm(&self, diameter: f64) -> f64 {
        self.width * PI * diameter
    }

    /// The cut-up in mm of a pipe of `diameter` for `key`, counted from
    /// the keyboard C.
    pub fn cut_up_mm(&self, diameter: f64, key: i32) -> f64 {
        self.cut_up.at(key) * self.width_mm(diameter)
    }

    /// The flue in mm of a pipe of `diameter` for `key`.
    pub fn flue_mm(&self, diameter: f64, key: i32) -> f64 {
        self.flue.at(key) * self.width_mm(diameter)
    }
}

/// Ising's number for a pipe at `hz` on `pressure`, with a flue (the
/// windway slit) of `flue` mm and a cut-up of `cut_up` mm.
pub fn ising(hz: f64, pressure: Pressure, flue: f64, cut_up: f64, celsius: f64) -> f64 {
    let v = jet_speed(pressure, celsius);
    let d = flue / 1000.0;
    let h = cut_up / 1000.0;
    v * (d / h.powi(3)).sqrt() / hz
}

/// The cut-up in mm that gives Ising number `target`.
pub fn cut_up_for(hz: f64, pressure: Pressure, flue: f64, target: f64, celsius: f64) -> f64 {
    let v = jet_speed(pressure, celsius);
    let d = flue / 1000.0;
    1000.0 * (v * v * d / (target * hz).powi(2)).cbrt()
}

/// How a pipe is expected to speak, from its Ising number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speech {
    /// Under 1.5: slow and soft, the cut-up is too high for the wind.
    Slow,
    /// 1.5 to 3: a full fundamental.
    Normal,
    /// Over 3: liable to jump to the octave, the cut-up is too low.
    Overblowing,
}

impl Speech {
    pub fn of(ising: f64) -> Speech {
        if ising < 1.5 {
            Speech::Slow
        } else if ising <= 3.0 {
            Speech::Normal
        } else {
            Speech::Overblowing
        }
    }
}

impl fmt::Display for Speech {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Speech::Slow => "slow",
            Speech::Normal => "normal",
            Speech::Overblowing => "overblowing",
        })
    }
}
