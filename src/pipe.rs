//! The speaking length of a flue pipe.
//!
//! An open pipe sounds near the frequency whose half wavelength is its
//! length, a stopped pipe near the one whose quarter wavelength is. The
//! air beyond the mouth and beyond an open top moves with the column, so
//! the pipe is made shorter than that by an end correction, which grows
//! with the diameter. Shops use a rule of thumb for it and leave the rest
//! to the tuning slide, so the correction is a number of diameters that a
//! builder can change to match their own practice.

use std::fmt;
use std::str::FromStr;

/// Absolute zero in degrees Celsius.
const KELVIN: f64 = 273.15;

/// The speed of sound in dry air at `celsius` degrees, in metres a second.
pub fn speed_of_sound(celsius: f64) -> f64 {
    331.3 * (1.0 + celsius / KELVIN).sqrt()
}

/// How far in cents a flue pipe's pitch moves when the air warms from
/// `from` to `to` degrees. About three cents a degree, sharp as it warms;
/// reeds barely move, which is why they go out against the flues.
pub fn pitch_drift(from: f64, to: f64) -> f64 {
    1200.0 * (speed_of_sound(to) / speed_of_sound(from)).log2()
}

/// Open or stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Construction {
    /// Open at the top: principals, most flutes, strings.
    Open,
    /// Closed by a stopper or cap: gedackts and bourdons, sounding an
    /// octave below an open pipe of the same length.
    Stopped,
}

impl Construction {
    /// The part of a wavelength the pipe body stands for.
    pub fn wavelengths(self) -> f64 {
        match self {
            Construction::Open => 0.5,
            Construction::Stopped => 0.25,
        }
    }

    /// The shop rule end correction, in diameters.
    pub fn default_correction(self) -> f64 {
        match self {
            Construction::Open => 5.0 / 3.0,
            Construction::Stopped => 0.8,
        }
    }
}

impl fmt::Display for Construction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Construction::Open => "open",
            Construction::Stopped => "stopped",
        })
    }
}

/// A construction that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseConstructionError(pub String);

impl fmt::Display for ParseConstructionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is neither open nor stopped", self.0)
    }
}

impl std::error::Error for ParseConstructionError {}

impl FromStr for Construction {
    type Err = ParseConstructionError;

    fn from_str(s: &str) -> Result<Construction, ParseConstructionError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "open" => Ok(Construction::Open),
            "stopped" | "closed" | "gedackt" | "gedeckt" | "capped" => Ok(Construction::Stopped),
            _ => Err(ParseConstructionError(s.trim().to_string())),
        }
    }
}

/// What the length of a pipe depends on besides its pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub construction: Construction,
    /// Inside diameter in mm.
    pub diameter: f64,
    /// End correction in diameters.
    pub correction: f64,
}

impl Body {
    /// A body with the shop rule correction.
    pub fn new(construction: Construction, diameter: f64) -> Body {
        Body {
            construction,
            diameter,
            correction: construction.default_correction(),
        }
    }

    /// The acoustic length in mm for `hz` at `celsius`, before the end
    /// correction.
    pub fn acoustic_length(&self, hz: f64, celsius: f64) -> f64 {
        1000.0 * speed_of_sound(celsius) * self.construction.wavelengths() / hz
    }

    /// The speaking length in mm, from the upper lip of the mouth to the
    /// top or the underside of the stopper. `None` when the correction
    /// would leave nothing: the pipe is too wide for its pitch.
    pub fn speaking_length(&self, hz: f64, celsius: f64) -> Option<f64> {
        let length = self.acoustic_length(hz, celsius) - self.correction * self.diameter;
        (length > self.diameter / 2.0).then_some(length)
    }

    /// The length and diameter ratio that decides how a flue speaks: a
    /// principal stands around fifteen diameters at 8 foot C,
    /// a wide flute far fewer.
    pub fn slenderness(&self, hz: f64, celsius: f64) -> Option<f64> {
        Some(self.speaking_length(hz, celsius)? / self.diameter)
    }
}

/// A frequency in hertz that would sound from a body of `length` mm.
pub fn frequency_of(length: f64, body: &Body, celsius: f64) -> f64 {
    let acoustic = length + body.correction * body.diameter;
    1000.0 * speed_of_sound(celsius) * body.construction.wavelengths() / acoustic
}
