//! Wind pressure, which organ builders still measure as the height of a
//! water column in a U tube gauge.

use std::fmt;
use std::str::FromStr;

/// Pascals in a millimetre of water.
pub const MM_WATER: f64 = 9.806_65;
/// Pascals in an inch of water.
pub const INCH_WATER: f64 = 249.088_9;

/// Air pressure above atmospheric.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Pressure(f64);

impl Pressure {
    pub const fn from_pascals(pa: f64) -> Pressure {
        Pressure(pa)
    }

    pub const fn from_mm_water(mm: f64) -> Pressure {
        Pressure(mm * MM_WATER)
    }

    pub fn pascals(self) -> f64 {
        self.0
    }

    pub fn mm_water(self) -> f64 {
        self.0 / MM_WATER
    }

    pub fn inches_water(self) -> f64 {
        self.0 / INCH_WATER
    }
}

impl fmt::Display for Pressure {
    /// In millimetres of water, the usual unit on a gauge.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("{:.0}mm", self.mm_water()))
    }
}

/// A pressure that could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot read {0:?} as a wind pressure; write 75mm, 3in, 735Pa or 7.4mbar")]
pub struct ParsePressureError(pub String);

impl FromStr for Pressure {
    type Err = ParsePressureError;

    /// Reads millimetres or inches of water (`75mm`, `75 mm wg`, `3in`,
    /// `3"`), or pascals, hectopascals, kilopascals and millibars. A bare
    /// number is millimetres of water.
    fn from_str(text: &str) -> Result<Pressure, ParsePressureError> {
        let s = text.trim();
        let bad = || ParsePressureError(s.to_string());
        let lower: String = s
            .to_ascii_lowercase()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let lower = lower
            .strip_suffix("wg")
            .or_else(|| lower.strip_suffix("wc"))
            .unwrap_or(&lower);
        let units: [(&str, f64); 8] = [
            ("mm", MM_WATER),
            ("in", INCH_WATER),
            ("\"", INCH_WATER),
            ("hpa", 100.0),
            ("kpa", 1000.0),
            ("mbar", 100.0),
            ("pa", 1.0),
            ("", MM_WATER),
        ];
        for (suffix, scale) in units {
            if let Some(number) = lower.strip_suffix(suffix) {
                let Ok(value) = number.parse::<f64>() else {
                    continue;
                };
                let pa = value * scale;
                // Above two metres of water is a steam whistle, not an organ.
                if !(pa > 0.0 && pa <= 2000.0 * MM_WATER) {
                    return Err(bad());
                }
                return Ok(Pressure(pa));
            }
        }
        Err(bad())
    }
}

/// The density of dry air at `celsius` and standard atmospheric pressure,
/// in kilograms a cubic metre.
pub fn air_density(celsius: f64) -> f64 {
    101_325.0 / (287.05 * (celsius + 273.15))
}

/// The speed of the jet leaving a flue at `pressure`, in metres a second.
pub fn jet_speed(pressure: Pressure, celsius: f64) -> f64 {
    (2.0 * pressure.pascals() / air_density(celsius)).sqrt()
}

/// The discharge coefficient of a flue slit: the jet is narrower than
/// the slit it leaves, so less air passes than the slit area suggests.
pub const DISCHARGE: f64 = 0.65;

/// The air a flue of `flue` by `width` mm passes at `pressure`, in
/// litres a minute.
pub fn flow(pressure: Pressure, flue: f64, width: f64, celsius: f64) -> f64 {
    let area = flue * width / 1e6;
    DISCHARGE * area * jet_speed(pressure, celsius) * 60_000.0
}
