//! The organ specification: a TOML file with the tuning, the divisions
//! and every flue stop in them.
//!
//! ```toml
//! [organ]
//! name = "St Aidan, Lowfield"
//! pitch = 440
//! temperature = 18
//! temperament = "vallotti"
//!
//! [[division]]
//! name = "Great"
//! wind = "80mm"
//!
//! [[division.stop]]
//! name = "Open Diapason"
//! footage = "8'"
//! scale = "normal +1"
//! ```

use std::fmt;
use std::path::Path;

use serde::Deserialize;

use crate::footage::Footage;
use crate::mixture::{Mixture, Section};
use crate::pipe::Construction;
use crate::pitch::Note;
use crate::rank::{Compass, Mutations, Rank, Tuning};
use crate::scale::Scale;
use crate::temperament::Temperament;
use crate::voicing::{parse_part, Mouth};
use crate::wind::Pressure;

/// The wind a division gets when the specification does not say.
pub const DEFAULT_WIND: &str = "75mm";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSpec {
    organ: RawOrgan,
    #[serde(default, rename = "division")]
    divisions: Vec<RawDivision>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOrgan {
    name: String,
    builder: Option<String>,
    pitch: Option<f64>,
    temperature: Option<f64>,
    temperament: Option<RawTemperament>,
    mutations: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawTemperament {
    Named(String),
    Written(WrittenTemperament),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenTemperament {
    name: String,
    fifths: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDivision {
    name: String,
    compass: Option<String>,
    wind: Option<String>,
    #[serde(default, rename = "stop")]
    stops: Vec<RawStop>,
    #[serde(default, rename = "mixture")]
    mixtures: Vec<RawMixture>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMixture {
    name: String,
    scale: Option<String>,
    mouth: Option<String>,
    cut_up: Option<String>,
    flue: Option<String>,
    correction: Option<f64>,
    breaks: Vec<RawSection>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSection {
    from: String,
    ranks: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStop {
    name: String,
    footage: String,
    construction: Option<String>,
    scale: Option<String>,
    mouth: Option<String>,
    cut_up: Option<String>,
    flue: Option<String>,
    correction: Option<f64>,
    compass: Option<String>,
}

/// A whole organ.
#[derive(Debug, Clone, PartialEq)]
pub struct Organ {
    pub name: String,
    pub builder: Option<String>,
    pub tuning: Tuning,
    pub divisions: Vec<Division>,
}

/// A division: one manual or the pedal, on one wind pressure.
#[derive(Debug, Clone, PartialEq)]
pub struct Division {
    pub name: String,
    pub compass: Compass,
    pub wind: Pressure,
    pub stops: Vec<Stop>,
    pub mixtures: Vec<Mixture>,
}

/// A stop of one rank.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub name: String,
    /// The keys the stop has pipes for, the division's unless the stop
    /// is a short one.
    pub compass: Compass,
    pub rank: Rank,
}

/// What is wrong with a specification, and where.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", self.describe())]
pub struct SpecError {
    /// The file, when the specification was read from one.
    pub file: Option<String>,
    /// Where in the organ, such as `Great, Open Diapason`, or the line
    /// and column of a syntax error.
    pub place: String,
    pub message: String,
}

impl SpecError {
    fn describe(&self) -> String {
        let file = self
            .file
            .as_ref()
            .map_or(String::new(), |f| format!("{f}: "));
        if self.place.is_empty() {
            format!("{file}{}", self.message)
        } else {
            format!("{file}{}: {}", self.place, self.message)
        }
    }
}

fn error(place: &str, field: &str, err: impl fmt::Display) -> SpecError {
    SpecError {
        file: None,
        place: place.to_string(),
        message: format!("{field}: {err}"),
    }
}

/// The 1-based line and column of byte `offset` in `text`.
fn line_col(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let col = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, col)
}

impl Organ {
    /// Reads a specification from TOML text.
    pub fn from_toml(text: &str) -> Result<Organ, SpecError> {
        let raw: RawSpec = toml::from_str(text).map_err(|e| {
            let place = match e.span() {
                Some(span) => {
                    let (line, col) = line_col(text, span.start);
                    format!("line {line}, column {col}")
                }
                None => String::new(),
            };
            SpecError {
                file: None,
                place,
                message: e.message().trim().to_string(),
            }
        })?;
        Organ::from_raw(raw)
    }

    /// Reads a specification file.
    pub fn load(path: &Path) -> Result<Organ, SpecError> {
        let name = path.display().to_string();
        let text = std::fs::read_to_string(path).map_err(|e| SpecError {
            file: Some(name.clone()),
            place: String::new(),
            message: e.to_string(),
        })?;
        Organ::from_toml(&text).map_err(|e| SpecError {
            file: Some(name),
            ..e
        })
    }

    fn from_raw(raw: RawSpec) -> Result<Organ, SpecError> {
        let organ = raw.organ;
        let tuning = tuning(&organ)?;
        let mut divisions: Vec<Division> = Vec::with_capacity(raw.divisions.len());
        for d in raw.divisions {
            if divisions
                .iter()
                .any(|x| x.name.eq_ignore_ascii_case(&d.name))
            {
                return Err(error(
                    &d.name,
                    "name",
                    "there are two divisions of this name",
                ));
            }
            divisions.push(division(d)?);
        }
        if divisions.is_empty() {
            return Err(error("organ", "division", "the organ has no divisions"));
        }
        Ok(Organ {
            name: organ.name,
            builder: organ.builder,
            tuning,
            divisions,
        })
    }

    /// The division of this name, ignoring case.
    pub fn division(&self, name: &str) -> Option<&Division> {
        self.divisions
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
    }

    /// Every stop of the organ with the division it belongs to.
    pub fn stops(&self) -> impl Iterator<Item = (&Division, &Stop)> {
        self.divisions
            .iter()
            .flat_map(|d| d.stops.iter().map(move |s| (d, s)))
    }
}

impl Division {
    /// The stop of this name, ignoring case.
    pub fn stop(&self, name: &str) -> Option<&Stop> {
        self.stops
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name))
    }
}

fn tuning(organ: &RawOrgan) -> Result<Tuning, SpecError> {
    let mut tuning = Tuning::default();
    if let Some(pitch) = organ.pitch {
        if !(380.0..=480.0).contains(&pitch) {
            return Err(error(
                "organ",
                "pitch",
                format!("a' = {pitch} is outside 380 to 480 hertz"),
            ));
        }
        tuning.a4 = pitch;
    }
    if let Some(t) = organ.temperature {
        if !(-10.0..=40.0).contains(&t) {
            return Err(error(
                "organ",
                "temperature",
                format!("{t} degrees is outside -10 to 40"),
            ));
        }
        tuning.celsius = t;
    }
    match &organ.temperament {
        None => {}
        Some(RawTemperament::Named(name)) => {
            tuning.temperament = Temperament::named(name).ok_or_else(|| {
                error(
                    "organ",
                    "temperament",
                    format!("no temperament is called {name:?}"),
                )
            })?;
        }
        Some(RawTemperament::Written(w)) => {
            let fifths: Vec<&str> = w.fifths.iter().map(String::as_str).collect();
            tuning.temperament = Temperament::from_written(&w.name, &fifths)
                .map_err(|e| error("organ", "temperament", e))?;
        }
    }
    if let Some(m) = &organ.mutations {
        tuning.mutations = match m.to_ascii_lowercase().as_str() {
            "pure" => Mutations::Pure,
            "tempered" => Mutations::Tempered,
            _ => {
                return Err(error(
                    "organ",
                    "mutations",
                    format!("{m:?} is neither pure nor tempered"),
                ))
            }
        };
    }
    Ok(tuning)
}

fn division(raw: RawDivision) -> Result<Division, SpecError> {
    let place = raw.name.clone();
    let compass = match &raw.compass {
        Some(c) => c.parse().map_err(|e| error(&place, "compass", e))?,
        None if raw.name.eq_ignore_ascii_case("pedal") => Compass::pedal(),
        None => Compass::manual(),
    };
    let wind: Pressure = raw
        .wind
        .as_deref()
        .unwrap_or(DEFAULT_WIND)
        .parse()
        .map_err(|e| error(&place, "wind", e))?;
    let mut stops: Vec<Stop> = Vec::with_capacity(raw.stops.len());
    for s in raw.stops {
        let at = format!("{place}, {}", s.name);
        if stops.iter().any(|x| x.name.eq_ignore_ascii_case(&s.name)) {
            return Err(error(
                &at,
                "name",
                "the division has two stops of this name",
            ));
        }
        stops.push(stop(&at, s, compass)?);
    }
    let mut mixtures: Vec<Mixture> = Vec::with_capacity(raw.mixtures.len());
    for m in raw.mixtures {
        let at = format!("{place}, {}", m.name);
        let taken = stops.iter().any(|x| x.name.eq_ignore_ascii_case(&m.name))
            || mixtures
                .iter()
                .any(|x| x.name.eq_ignore_ascii_case(&m.name));
        if taken {
            return Err(error(
                &at,
                "name",
                "the division has two stops of this name",
            ));
        }
        mixtures.push(mixture(&at, m, &compass)?);
    }
    Ok(Division {
        name: raw.name,
        compass,
        wind,
        stops,
        mixtures,
    })
}

fn mouth(
    at: &str,
    width: Option<&str>,
    cut_up: Option<&str>,
    flue: Option<&str>,
) -> Result<Mouth, SpecError> {
    let mut mouth = Mouth::default();
    if let Some(f) = flue {
        mouth.flue = parse_part(f).map_err(|e| error(at, "flue", e))?;
        if mouth.flue > 0.05 {
            return Err(error(
                at,
                "flue",
                "a flue wider than a twentieth of the mouth is a slot, not a flue",
            ));
        }
    }
    if let Some(m) = width {
        mouth.width = parse_part(m).map_err(|e| error(at, "mouth", e))?;
    }
    if let Some(c) = cut_up {
        mouth.cut_up = parse_part(c).map_err(|e| error(at, "cut_up", e))?;
    }
    Ok(mouth)
}

fn correction(at: &str, value: Option<f64>) -> Result<Option<f64>, SpecError> {
    match value {
        Some(c) if !(0.0..=4.0).contains(&c) => Err(error(
            at,
            "correction",
            format!("{c} diameters is outside 0 to 4"),
        )),
        other => Ok(other),
    }
}

fn mixture(at: &str, raw: RawMixture, compass: &Compass) -> Result<Mixture, SpecError> {
    let scale = match &raw.scale {
        Some(s) => s.parse::<Scale>().map_err(|e| error(at, "scale", e))?,
        None => Scale::normal(),
    };
    let mut sections = Vec::with_capacity(raw.breaks.len());
    for b in &raw.breaks {
        let from: Note = b.from.parse().map_err(|e| error(at, "breaks", e))?;
        let ranks = b
            .ranks
            .iter()
            .map(|r| r.parse::<Footage>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| error(at, "breaks", e))?;
        sections.push(Section { from, ranks });
    }
    let m = Mixture {
        name: raw.name,
        sections,
        scale,
        mouth: mouth(
            at,
            raw.mouth.as_deref(),
            raw.cut_up.as_deref(),
            raw.flue.as_deref(),
        )?,
        correction: correction(at, raw.correction)?,
    };
    m.check(compass).map_err(|e| error(at, "breaks", e))?;
    Ok(m)
}

fn stop(at: &str, raw: RawStop, division: Compass) -> Result<Stop, SpecError> {
    let footage: Footage = raw.footage.parse().map_err(|e| error(at, "footage", e))?;
    let mut rank = Rank::new(&raw.name, footage);
    if let Some(c) = &raw.construction {
        rank.construction = c
            .parse::<Construction>()
            .map_err(|e| error(at, "construction", e))?;
    }
    if let Some(s) = &raw.scale {
        rank.scale = s.parse::<Scale>().map_err(|e| error(at, "scale", e))?;
    }
    rank.mouth = mouth(
        at,
        raw.mouth.as_deref(),
        raw.cut_up.as_deref(),
        raw.flue.as_deref(),
    )?;
    rank.correction = correction(at, raw.correction)?;
    let compass = match &raw.compass {
        None => division,
        Some(c) => {
            let c: Compass = c.parse().map_err(|e| error(at, "compass", e))?;
            if !division.contains(c.low) || !division.contains(c.high) {
                return Err(error(
                    at,
                    "compass",
                    format!("{c} runs outside the division's {division}"),
                ));
            }
            c
        }
    };
    Ok(Stop {
        name: raw.name,
        compass,
        rank,
    })
}
