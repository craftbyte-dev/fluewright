//! A rank of pipes and its pipe schedule: one line for every pipe, with
//! everything the pipe maker needs to cut and form it.

use std::fmt;
use std::str::FromStr;

use crate::footage::{Footage, Kind};
use crate::pipe::{Body, Construction};
use crate::pitch::{Note, ParseNoteError, KEYBOARD_C};
use crate::scale::{half_tones_against_normal, position, Scale};
use crate::temperament::Temperament;
use crate::voicing::Mouth;

/// The keys of a manual or pedalboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Compass {
    pub low: Note,
    pub high: Note,
}

impl Compass {
    /// C to g''', the usual manual of 56 notes.
    pub fn manual() -> Compass {
        Compass {
            low: "C".parse().expect("C"),
            high: "g'''".parse().expect("g'''"),
        }
    }

    /// C to f', the usual pedalboard of 30 notes.
    pub fn pedal() -> Compass {
        Compass {
            low: "C".parse().expect("C"),
            high: "f'".parse().expect("f'"),
        }
    }

    pub fn len(&self) -> usize {
        (self.high.interval_from(self.low) + 1) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.high < self.low
    }

    pub fn keys(&self) -> impl Iterator<Item = Note> {
        Note::range(self.low, self.high)
    }

    pub fn contains(&self, note: Note) -> bool {
        self.low <= note && note <= self.high
    }
}

impl fmt::Display for Compass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("{}-{}", self.low, self.high))
    }
}

/// A compass that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseCompassError {
    Malformed(String),
    Note(ParseNoteError),
    Backwards(String),
}

impl fmt::Display for ParseCompassError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseCompassError::Malformed(s) => {
                write!(f, "cannot read {s:?} as a compass; write it like C-g'''")
            }
            ParseCompassError::Note(e) => e.fmt(f),
            ParseCompassError::Backwards(s) => {
                write!(f, "the compass {s} runs downwards")
            }
        }
    }
}

impl std::error::Error for ParseCompassError {}

impl FromStr for Compass {
    type Err = ParseCompassError;

    /// Reads `C-g'''`, `C–a'''` or `C to f'`.
    fn from_str(text: &str) -> Result<Compass, ParseCompassError> {
        let s = text.trim();
        let (low, high) = s
            .split_once(" to ")
            .or_else(|| s.split_once('\u{2013}'))
            .or_else(|| s.split_once('-'))
            .ok_or_else(|| ParseCompassError::Malformed(s.to_string()))?;
        let low: Note = low.parse().map_err(ParseCompassError::Note)?;
        let high: Note = high.parse().map_err(ParseCompassError::Note)?;
        if high < low {
            return Err(ParseCompassError::Backwards(s.to_string()));
        }
        Ok(Compass { low, high })
    }
}

/// How mutation ranks are tuned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mutations {
    /// Pure against the 8 foot of the same key, so the quint and tierce
    /// fuse with it. The usual practice.
    #[default]
    Pure,
    /// To the tempered pitch of the nearest note, as if they were unison
    /// ranks.
    Tempered,
}

/// What every rank of an organ is tuned and measured against.
#[derive(Debug, Clone, PartialEq)]
pub struct Tuning {
    pub temperament: Temperament,
    /// The pitch of `a'` in hertz.
    pub a4: f64,
    /// The temperature the organ is tuned at.
    pub celsius: f64,
    pub mutations: Mutations,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning {
            temperament: Temperament::equal(),
            a4: 440.0,
            celsius: 18.0,
            mutations: Mutations::Pure,
        }
    }
}

impl Tuning {
    /// The frequency of the pipe for `key` in a rank of `footage`.
    pub fn frequency(&self, footage: Footage, key: Note) -> Option<f64> {
        let unison = |offset: i32| {
            key.transpose(offset)
                .map(|n| self.temperament.frequency(n, self.a4))
        };
        match (footage.kind(), self.mutations) {
            (Kind::Unison, _) | (_, Mutations::Tempered) => unison(footage.key_offset()),
            (_, Mutations::Pure) => {
                key.transpose(footage.key_offset())?;
                Some(unison(0)? * footage.harmonic().as_f64())
            }
        }
    }
}

/// One rank of flue pipes.
#[derive(Debug, Clone, PartialEq)]
pub struct Rank {
    pub name: String,
    pub footage: Footage,
    pub construction: Construction,
    pub scale: Scale,
    pub mouth: Mouth,
    /// End correction in diameters, when not the shop rule.
    pub correction: Option<f64>,
}

impl Rank {
    /// An open rank on the normal scale with a quarter mouth.
    pub fn new(name: &str, footage: Footage) -> Rank {
        Rank {
            name: name.to_string(),
            footage,
            construction: Construction::Open,
            scale: Scale::normal(),
            mouth: Mouth::default(),
            correction: None,
        }
    }

    /// The pipe for `key`. Scales count keys from the bottom C of the
    /// keyboard, so a rank that starts higher up, a treble cornet from
    /// middle C say, keeps the diameters it would have in a full rank.
    pub fn pipe(&self, key: Note, tuning: &Tuning) -> Result<PipeSpec, RankError> {
        let index = key.interval_from(KEYBOARD_C);
        let hz = tuning
            .frequency(self.footage, key)
            .ok_or(RankError::TooHigh { key })?;
        let diameter = self.scale.diameter(self.footage, index);
        let mut body = Body::new(self.construction, diameter);
        if let Some(c) = self.correction {
            body.correction = c;
        }
        let length = body
            .speaking_length(hz, tuning.celsius)
            .ok_or(RankError::TooWide { key, diameter })?;
        Ok(PipeSpec {
            key,
            hz,
            diameter,
            length,
            mouth_width: self.mouth.width_mm(diameter),
            cut_up: self.mouth.cut_up_mm(diameter),
            half_tones: half_tones_against_normal(position(self.footage, index), diameter),
        })
    }

    /// The pipe schedule over `compass`.
    pub fn schedule(&self, compass: &Compass, tuning: &Tuning) -> Result<Vec<PipeSpec>, RankError> {
        compass.keys().map(|key| self.pipe(key, tuning)).collect()
    }
}

/// One pipe of a rank.
#[derive(Debug, Clone, PartialEq)]
pub struct PipeSpec {
    /// The key it speaks on.
    pub key: Note,
    pub hz: f64,
    /// Inside diameter, mm.
    pub diameter: f64,
    /// Speaking length, mm.
    pub length: f64,
    pub mouth_width: f64,
    pub cut_up: f64,
    /// The diameter against the normal scale, in half tones.
    pub half_tones: f64,
}

/// Why a rank cannot be made over a compass.
#[derive(Debug, Clone, PartialEq)]
pub enum RankError {
    /// The pipe for this key would sound above the highest note.
    TooHigh { key: Note },
    /// The pipe for this key is too wide to have any speaking length.
    TooWide { key: Note, diameter: f64 },
}

impl fmt::Display for RankError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RankError::TooHigh { key } => {
                write!(
                    f,
                    "the pipe for {key} would sound above the top of the range"
                )
            }
            RankError::TooWide { key, diameter } => write!(
                f,
                "the pipe for {key} is too wide at {diameter:.1}mm to speak at its pitch"
            ),
        }
    }
}

impl std::error::Error for RankError {}
