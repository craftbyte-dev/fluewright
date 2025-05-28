//! Pipe metal: how much sheet a rank takes and what it weighs, which is
//! most of what a metal flue stop costs.
//!
//! Organ metal is an alloy of tin and lead cast into sheet on a bench and
//! planed to thickness. A pipe is a cylinder of sheet for the body and a
//! cone for the foot; thin sheet for the trebles, thicker for the bass so
//! the big pipes do not collapse under their own weight.

use std::f64::consts::PI;
use std::fmt;
use std::str::FromStr;

use crate::rank::PipeSpec;

/// Density of tin, g/cm³.
pub const TIN: f64 = 7.29;
/// Density of lead, g/cm³.
pub const LEAD: f64 = 11.34;

/// What the pipes are made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Alloy {
    /// Tin and lead, with this part of tin by weight.
    TinLead(f64),
    Zinc,
    Copper,
}

impl Alloy {
    /// Spotted metal, about half tin, the usual front pipe and principal
    /// metal; the spots form as it cools.
    pub const SPOTTED: Alloy = Alloy::TinLead(0.5);
    /// Plain or common metal, about a third tin, for inside work.
    pub const PLAIN: Alloy = Alloy::TinLead(0.3);

    /// Density in g/cm³. A tin and lead alloy is mixed by weight, so its
    /// specific volume is the weighted sum of the two.
    pub fn density(self) -> f64 {
        match self {
            Alloy::TinLead(tin) => 1.0 / (tin / TIN + (1.0 - tin) / LEAD),
            Alloy::Zinc => 7.13,
            Alloy::Copper => 8.96,
        }
    }
}

impl Default for Alloy {
    fn default() -> Alloy {
        Alloy::SPOTTED
    }
}

impl fmt::Display for Alloy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match *self {
            Alloy::TinLead(t) => format!("{:.0}% tin", t * 100.0),
            Alloy::Zinc => "zinc".to_string(),
            Alloy::Copper => "copper".to_string(),
        };
        f.pad(&text)
    }
}

/// An alloy that could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot read {0:?} as pipe metal; write spotted, plain, tin, 75% tin, zinc or copper")]
pub struct ParseAlloyError(pub String);

impl FromStr for Alloy {
    type Err = ParseAlloyError;

    fn from_str(text: &str) -> Result<Alloy, ParseAlloyError> {
        let s = text.trim().to_ascii_lowercase();
        let bad = || ParseAlloyError(text.trim().to_string());
        match s.as_str() {
            "spotted" | "spotted metal" => return Ok(Alloy::SPOTTED),
            "plain" | "plain metal" | "common" | "common metal" => return Ok(Alloy::PLAIN),
            "tin" => return Ok(Alloy::TinLead(0.9)),
            "lead" => return Ok(Alloy::TinLead(0.0)),
            "zinc" => return Ok(Alloy::Zinc),
            "copper" => return Ok(Alloy::Copper),
            _ => {}
        }
        let percent = s
            .strip_suffix("tin")
            .map(str::trim)
            .and_then(|p| p.strip_suffix('%'))
            .ok_or_else(bad)?;
        let p: f64 = percent.trim().parse().map_err(|_| bad())?;
        if (0.0..=100.0).contains(&p) {
            Ok(Alloy::TinLead(p / 100.0))
        } else {
            Err(bad())
        }
    }
}

/// The thinnest sheet that is planed for a pipe, mm.
pub const THINNEST: f64 = 0.4;
/// How much longer than its speaking length a pipe body is cut, for the
/// tuning slide or cap to work on.
pub const TUNING_ALLOWANCE: f64 = 0.06;

/// The shop rule thickness for a pipe of `diameter` mm.
pub fn default_sheet(diameter: f64) -> f64 {
    THINNEST + 0.009 * diameter
}

/// How a rank is made.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Making {
    pub alloy: Alloy,
    /// The sheet thickness of the largest pipe, mm; the rest go down with
    /// the square root of the diameter. `None` uses the shop rule.
    pub sheet: Option<f64>,
}

/// The length of a pipe foot, from toe to languid, for a pipe of
/// `diameter` mm: a standard 150 mm in the treble, longer in the bass.
pub fn foot_length(diameter: f64) -> f64 {
    (150.0 + (diameter - 30.0).max(0.0) * 1.2).min(300.0)
}

/// The sheet in one pipe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    /// mm².
    pub area: f64,
    /// mm.
    pub thickness: f64,
    /// grams.
    pub weight: f64,
}

impl Making {
    /// The sheet thickness for a pipe of `diameter` in a rank whose
    /// largest pipe is `largest`.
    pub fn thickness(&self, diameter: f64, largest: f64) -> f64 {
        match self.sheet {
            None => default_sheet(diameter),
            Some(t) => (t * (diameter / largest).sqrt()).max(THINNEST),
        }
    }

    /// The sheet for one pipe: a body cut long for tuning and a foot
    /// coned from a toe a quarter of the diameter.
    pub fn sheet(&self, pipe: &PipeSpec, largest: f64) -> Sheet {
        let d = pipe.diameter;
        let body = PI * d * pipe.length * (1.0 + TUNING_ALLOWANCE);
        let toe = d / 4.0;
        let foot = foot_length(d);
        let slant = (foot * foot + ((d - toe) / 2.0).powi(2)).sqrt();
        let cone = PI * (d + toe) / 2.0 * slant;
        let area = body + cone;
        let thickness = self.thickness(d, largest);
        // mm³ to cm³ is a thousandth, and g/cm³ gives grams.
        let weight = area * thickness / 1000.0 * self.alloy.density();
        Sheet {
            area,
            thickness,
            weight,
        }
    }

    /// The sheet for a whole rank: area in m² and weight in kg.
    pub fn total(&self, pipes: &[PipeSpec]) -> (f64, f64) {
        let largest = pipes.iter().map(|p| p.diameter).fold(0.0, f64::max);
        pipes.iter().fold((0.0, 0.0), |(a, w), p| {
            let s = self.sheet(p, largest);
            (a + s.area / 1e6, w + s.weight / 1000.0)
        })
    }
}
