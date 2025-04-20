//! Mixtures: several high ranks drawn on one stop knob.
//!
//! A mixture's ranks are too high to run the whole compass, so every so
//! often each rank breaks back, usually by an octave, and the composition
//! is written as the footages sounding from each break, longest first.
//! A pipe maker makes the pipes row by row, a row being the first,
//! second or third footage of every section in turn.

use std::fmt;

use crate::footage::Footage;
use crate::pipe::Construction;
use crate::pitch::{Note, HIGHEST};
use crate::rank::{Compass, PipeSpec, Rank, RankError, Tuning};
use crate::scale::Scale;
use crate::voicing::Mouth;

/// The ranks sounding from one key up to the next break.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub from: Note,
    /// Longest footage first, as compositions are written.
    pub ranks: Vec<Footage>,
}

/// A mixture stop.
#[derive(Debug, Clone, PartialEq)]
pub struct Mixture {
    pub name: String,
    pub sections: Vec<Section>,
    pub scale: Scale,
    pub mouth: Mouth,
    pub correction: Option<f64>,
}

/// One pipe of a mixture.
#[derive(Debug, Clone, PartialEq)]
pub struct MixturePipe {
    /// Which row it belongs to, 0 for the first.
    pub row: usize,
    pub footage: Footage,
    pub pipe: PipeSpec,
}

/// One rank changing at a break.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub row: usize,
    pub before: Option<Footage>,
    pub after: Option<Footage>,
}

impl Change {
    /// How far the row moves at the break in semitones, negative when it
    /// breaks back.
    pub fn semitones(&self) -> Option<f64> {
        Some(self.after?.semitones() - self.before?.semitones())
    }
}

/// A break: the key where the composition changes, and how.
#[derive(Debug, Clone, PartialEq)]
pub struct Break {
    pub at: Note,
    pub changes: Vec<Change>,
}

/// Why a mixture's composition is not one that can be made.
#[derive(Debug, Clone, PartialEq)]
pub enum MixtureError {
    NoSections,
    EmptySection(Note),
    /// The first section starts above the bottom of the compass.
    StartsLate {
        from: Note,
        low: Note,
    },
    /// A section starts at or below the one before it.
    OutOfOrder(Note),
    /// A section repeats a footage or does not list the longest first.
    Order(Note),
    /// A rank would sound above the top of the range before it breaks.
    TooHigh {
        footage: Footage,
        key: Note,
    },
    /// Only position based scales work for ranks of changing footage.
    Scale,
    Rank(RankError),
}

impl fmt::Display for MixtureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MixtureError::NoSections => write!(f, "a mixture needs at least one section"),
            MixtureError::EmptySection(n) => write!(f, "the section from {n} has no ranks"),
            MixtureError::StartsLate { from, low } => write!(
                f,
                "the first section starts at {from}, above the bottom key {low}"
            ),
            MixtureError::OutOfOrder(n) => {
                write!(
                    f,
                    "the section from {n} does not start above the one before"
                )
            }
            MixtureError::Order(n) => write!(
                f,
                "the section from {n} must list each footage once, longest first"
            ),
            MixtureError::TooHigh { footage, key } => write!(
                f,
                "the {footage} rank would sound above the top of the range at {key}; \
                 break it back lower"
            ),
            MixtureError::Scale => write!(
                f,
                "a mixture scale must be the normal scale or so many half tones from it"
            ),
            MixtureError::Rank(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for MixtureError {}

/// A number of ranks in Roman numerals, as engraved on a mixture knob.
pub fn roman(n: usize) -> String {
    const NUMERALS: [(usize, &str); 6] =
        [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I"), (0, "")];
    let mut left = n;
    let mut out = String::new();
    for (value, numeral) in NUMERALS {
        while value > 0 && left >= value {
            out.push_str(numeral);
            left -= value;
        }
    }
    out
}

impl Mixture {
    /// Checks the composition against `compass`.
    pub fn check(&self, compass: &Compass) -> Result<(), MixtureError> {
        if !matches!(self.scale, Scale::Normal { .. }) {
            return Err(MixtureError::Scale);
        }
        let first = self.sections.first().ok_or(MixtureError::NoSections)?;
        if first.from > compass.low {
            return Err(MixtureError::StartsLate {
                from: first.from,
                low: compass.low,
            });
        }
        for (i, section) in self.sections.iter().enumerate() {
            if section.ranks.is_empty() {
                return Err(MixtureError::EmptySection(section.from));
            }
            if i > 0 && section.from <= self.sections[i - 1].from {
                return Err(MixtureError::OutOfOrder(section.from));
            }
            let rising = section
                .ranks
                .windows(2)
                .all(|w| w[0].semitones() < w[1].semitones());
            if !rising {
                return Err(MixtureError::Order(section.from));
            }
            let top = self.section_top(i, compass);
            for &footage in &section.ranks {
                if top.midi() + footage.key_offset() > HIGHEST {
                    return Err(MixtureError::TooHigh { footage, key: top });
                }
            }
        }
        Ok(())
    }

    /// The last key of section `i` within `compass`.
    fn section_top(&self, i: usize, compass: &Compass) -> Note {
        match self.sections.get(i + 1) {
            Some(next) => next
                .from
                .transpose(-1)
                .expect("a later section starts above a key")
                .min(compass.high),
            None => compass.high,
        }
    }

    /// The section sounding on `key`.
    pub fn section_at(&self, key: Note) -> Option<&Section> {
        self.sections.iter().rev().find(|s| s.from <= key)
    }

    /// The fewest and most ranks in any section.
    pub fn rank_count(&self) -> (usize, usize) {
        let counts = self.sections.iter().map(|s| s.ranks.len());
        (counts.clone().min().unwrap_or(0), counts.max().unwrap_or(0))
    }

    /// The rank count as a knob shows it: `IV`, or `III-V` when it grows.
    pub fn ranks_label(&self) -> String {
        match self.rank_count() {
            (lo, hi) if lo == hi => roman(lo),
            (lo, hi) => format!("{}-{}", roman(lo), roman(hi)),
        }
    }

    /// How the composition changes at each break.
    pub fn breaks(&self) -> Vec<Break> {
        self.sections
            .windows(2)
            .map(|w| {
                let rows = w[0].ranks.len().max(w[1].ranks.len());
                let changes = (0..rows)
                    .map(|row| Change {
                        row,
                        before: w[0].ranks.get(row).copied(),
                        after: w[1].ranks.get(row).copied(),
                    })
                    .collect();
                Break {
                    at: w[1].from,
                    changes,
                }
            })
            .collect()
    }

    /// Every pipe over `compass`, key by key and row by row.
    pub fn pipes(
        &self,
        compass: &Compass,
        tuning: &Tuning,
    ) -> Result<Vec<MixturePipe>, MixtureError> {
        self.check(compass)?;
        let mut out = Vec::new();
        for key in compass.keys() {
            let section = self
                .section_at(key)
                .expect("checked: the first section starts low");
            for (row, &footage) in section.ranks.iter().enumerate() {
                let rank = Rank {
                    name: self.name.clone(),
                    footage,
                    construction: Construction::Open,
                    scale: self.scale.clone(),
                    mouth: self.mouth,
                    correction: self.correction,
                };
                let pipe = rank.pipe(key, tuning).map_err(MixtureError::Rank)?;
                out.push(MixturePipe { row, footage, pipe });
            }
        }
        Ok(out)
    }

    /// How many pipes the mixture has over `compass`.
    pub fn pipe_count(&self, compass: &Compass) -> usize {
        compass
            .keys()
            .filter_map(|k| self.section_at(k))
            .map(|s| s.ranks.len())
            .sum()
    }
}

impl fmt::Display for Section {
    /// `c': 2 2/3' 2' 1 1/3' 1'`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ranks: Vec<String> = self.ranks.iter().map(Footage::to_string).collect();
        write!(f, "{}: {}", self.from, ranks.join(" "))
    }
}
