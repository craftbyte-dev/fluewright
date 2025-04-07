//! Keys and the names organ builders give them.
//!
//! Builders and tuners mostly write Helmholtz names: `C` is the bottom key
//! of an ordinary manual (scientific C2), `c` the octave above, then `c'`,
//! `c''` and so on, with `CC` and `CCC` below. A digit after a lower case
//! letter counts primes, so `c1` is `c'`. A digit after an upper case
//! letter is read as scientific pitch instead, so `C4` is middle C, `c'`.

use std::fmt;
use std::str::FromStr;

/// The names of the twelve pitch classes, sharps only, from C.
pub const PITCH_CLASSES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// A key, counted in semitones with middle C as 60 (the MIDI numbering).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Note(i32);

/// The bottom C of a manual or pedalboard, which scales count keys from.
pub const KEYBOARD_C: Note = Note(36);
/// Middle C, `c'`.
pub const MIDDLE_C: Note = Note(60);
/// The tuning A, `a'`.
pub const A440_KEY: Note = Note(69);

/// Lowest and highest key numbers a note may have. Below the 64 foot C
/// and above the top of a 1/8 foot rank nothing is made as a pipe.
pub const LOWEST: i32 = 0;
pub const HIGHEST: i32 = 132;

impl Note {
    /// The note with the given key number.
    pub fn from_midi(n: i32) -> Result<Note, ParseNoteError> {
        if (LOWEST..=HIGHEST).contains(&n) {
            Ok(Note(n))
        } else {
            Err(ParseNoteError::OutOfRange(n))
        }
    }

    pub fn midi(self) -> i32 {
        self.0
    }

    /// 0 for C up to 11 for B.
    pub fn pitch_class(self) -> usize {
        self.0.rem_euclid(12) as usize
    }

    /// The scientific octave number: middle C is in octave 4.
    pub fn octave(self) -> i32 {
        self.0.div_euclid(12) - 1
    }

    /// The note `semitones` higher, or lower when negative, if it is still
    /// within range.
    pub fn transpose(self, semitones: i32) -> Option<Note> {
        Note::from_midi(self.0 + semitones).ok()
    }

    /// Semitones from `other` up to this note.
    pub fn interval_from(self, other: Note) -> i32 {
        self.0 - other.0
    }

    /// The scientific name, such as `C#4`.
    pub fn scientific(self) -> String {
        format!("{}{}", PITCH_CLASSES[self.pitch_class()], self.octave())
    }

    /// The frequency in equal temperament with `a'` at `a4` hertz.
    pub fn equal_frequency(self, a4: f64) -> f64 {
        a4 * 2f64.powf(f64::from(self.0 - A440_KEY.0) / 12.0)
    }

    /// Every key from `low` to `high` inclusive.
    pub fn range(low: Note, high: Note) -> impl Iterator<Item = Note> {
        (low.0..=high.0).map(Note)
    }
}

impl fmt::Display for Note {
    /// The Helmholtz name, such as `C`, `f#`, `c'''` or `GG`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let class = PITCH_CLASSES[self.pitch_class()];
        let octave = self.octave();
        if octave >= 3 {
            let mut name = class.to_ascii_lowercase();
            for _ in 3..octave {
                name.push('\'');
            }
            f.pad(&name)
        } else {
            let letter = &class[..1];
            let mut name = letter.repeat((3 - octave) as usize);
            name.push_str(&class[1..]);
            f.pad(&name)
        }
    }
}

/// Why a note name could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseNoteError {
    Empty,
    BadLetter(String),
    BadOctave(String),
    OutOfRange(i32),
}

impl fmt::Display for ParseNoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseNoteError::Empty => write!(f, "empty note name"),
            ParseNoteError::BadLetter(s) => write!(f, "{s:?} does not start with a note letter"),
            ParseNoteError::BadOctave(s) => write!(f, "cannot read the octave of {s:?}"),
            ParseNoteError::OutOfRange(n) => {
                write!(f, "key {n} is outside {LOWEST} to {HIGHEST}")
            }
        }
    }
}

impl std::error::Error for ParseNoteError {}

impl FromStr for Note {
    type Err = ParseNoteError;

    fn from_str(text: &str) -> Result<Note, ParseNoteError> {
        let s = text.trim();
        let mut chars = s.chars().peekable();
        let first = chars.next().ok_or(ParseNoteError::Empty)?;
        let class = match first.to_ascii_uppercase() {
            'C' => 0,
            'D' => 2,
            'E' => 4,
            'F' => 5,
            'G' => 7,
            'A' => 9,
            'B' => 11,
            _ => return Err(ParseNoteError::BadLetter(s.to_string())),
        };
        let upper = first.is_ascii_uppercase();

        // Repeated capitals go down an octave each: CC, CCC.
        let mut repeats = 0;
        if upper {
            while chars.peek() == Some(&first) {
                chars.next();
                repeats += 1;
            }
        }
        let mut accidental = 0;
        while let Some(&c) = chars.peek() {
            match c {
                '#' => accidental += 1,
                'b' => accidental -= 1,
                _ => break,
            }
            chars.next();
        }
        let rest: String = chars.collect();
        let bad = || ParseNoteError::BadOctave(s.to_string());

        let octave = if upper {
            if rest.is_empty() {
                2 - repeats
            } else if repeats > 0 {
                return Err(bad());
            } else {
                rest.parse::<i32>().map_err(|_| bad())?
            }
        } else if rest.is_empty() {
            3
        } else if rest.chars().all(|c| c == '\'') {
            3 + rest.len() as i32
        } else {
            let primes = rest.parse::<i32>().map_err(|_| bad())?;
            if primes < 0 {
                return Err(bad());
            }
            3 + primes
        };
        Note::from_midi((octave + 1) * 12 + class + accidental)
    }
}
