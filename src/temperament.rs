//! Temperaments, described the way tuners think of them: as a circle of
//! twelve fifths, each narrowed from pure by some part of a comma.
//!
//! Twelve pure fifths overshoot seven octaves by the Pythagorean comma, so
//! the narrowings round the circle have to add up to exactly that comma.
//! A temperament that leaves one fifth to take whatever is left over (the
//! wolf of meantone, or of Pythagorean tuning) says so with a rest.

use std::fmt;

use crate::pitch::Note;

/// A pure fifth, 3:2, in cents.
pub const PURE_FIFTH: f64 = 701.955_000_865_387_4;
/// Twelve pure fifths less seven octaves.
pub const PYTHAGOREAN_COMMA: f64 = 23.460_010_384_649_4;
/// Four pure fifths less a pure major third and two octaves, 81:80.
pub const SYNTONIC_COMMA: f64 = 21.506_289_596_715_6;
/// The difference between the two commas.
pub const SCHISMA: f64 = PYTHAGOREAN_COMMA - SYNTONIC_COMMA;

/// How far round the circle closing may miss before it is an error.
const CLOSE_ENOUGH: f64 = 0.01;

/// The pitch classes round the circle of fifths from C. Fifth `i` of a
/// temperament runs from `CIRCLE[i]` up to `CIRCLE[i + 1]`, so fifth 0 is
/// C to G and fifth 11 is F to C.
pub const CIRCLE: [usize; 12] = [0, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10, 5];

/// The commas a fifth is narrowed by a part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comma {
    Pythagorean,
    Syntonic,
}

impl Comma {
    pub fn cents(self) -> f64 {
        match self {
            Comma::Pythagorean => PYTHAGOREAN_COMMA,
            Comma::Syntonic => SYNTONIC_COMMA,
        }
    }

    /// `num/den` of the comma, in cents.
    pub fn part(self, num: i32, den: i32) -> f64 {
        self.cents() * f64::from(num) / f64::from(den)
    }
}

/// A temperament: twelve fifths and the pitches that follow from them.
#[derive(Debug, Clone, PartialEq)]
pub struct Temperament {
    name: String,
    narrowing: [f64; 12],
    offsets: [f64; 12],
}

/// Why a set of fifths is not a temperament.
#[derive(Debug, Clone, PartialEq)]
pub enum TemperamentError {
    /// The narrowings do not add up to the Pythagorean comma.
    DoesNotClose { left_over: f64 },
    /// More than one fifth was left to take the rest.
    TwoRests,
}

impl fmt::Display for TemperamentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemperamentError::DoesNotClose { left_over } => write!(
                f,
                "the circle of fifths does not close: {left_over:+.3} cents left over"
            ),
            TemperamentError::TwoRests => {
                write!(f, "only one fifth can take what is left over")
            }
        }
    }
}

impl std::error::Error for TemperamentError {}

impl Temperament {
    /// A temperament from the narrowing of each fifth in cents, `None`
    /// for the one fifth (if any) that takes what is left of the comma.
    pub fn from_fifths(
        name: &str,
        fifths: [Option<f64>; 12],
    ) -> Result<Temperament, TemperamentError> {
        let rests = fifths.iter().filter(|f| f.is_none()).count();
        if rests > 1 {
            return Err(TemperamentError::TwoRests);
        }
        let given: f64 = fifths.iter().flatten().sum();
        let left_over = PYTHAGOREAN_COMMA - given;
        if rests == 0 && left_over.abs() > CLOSE_ENOUGH {
            return Err(TemperamentError::DoesNotClose { left_over });
        }
        let mut narrowing = [0.0; 12];
        for (slot, fifth) in narrowing.iter_mut().zip(fifths) {
            *slot = fifth.unwrap_or(left_over);
        }
        let mut offsets = [0.0; 12];
        let mut at = 0.0;
        for i in 0..11 {
            at = (at + PURE_FIFTH - narrowing[i]).rem_euclid(1200.0);
            offsets[CIRCLE[i + 1]] = at;
        }
        Ok(Temperament {
            name: name.to_string(),
            narrowing,
            offsets,
        })
    }

    /// Every fifth narrowed by the same amount: twelve equal semitones.
    pub fn equal() -> Temperament {
        Temperament::from_fifths("equal", [Some(PYTHAGOREAN_COMMA / 12.0); 12])
            .expect("equal temperament closes")
    }

    /// Eleven pure fifths and a wolf between G sharp and E flat.
    pub fn pythagorean() -> Temperament {
        let mut fifths = [Some(0.0); 12];
        fifths[8] = None;
        Temperament::from_fifths("pythagorean", fifths).expect("one rest")
    }

    /// Meantone with each fifth narrowed by `1/den` of the syntonic comma
    /// and the wolf between G sharp and E flat. A quarter gives pure major
    /// thirds; a sixth is the milder meantone of many eighteenth century
    /// organs.
    pub fn meantone(den: i32) -> Temperament {
        let mut fifths = [Some(Comma::Syntonic.part(1, den)); 12];
        fifths[8] = None;
        let name = match den {
            4 => "quarter-comma meantone".to_string(),
            6 => "sixth-comma meantone".to_string(),
            _ => format!("1/{den}-comma meantone"),
        };
        Temperament::from_fifths(&name, fifths).expect("one rest")
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The narrowing of fifth `i` round the circle in cents; negative when
    /// the fifth is wide, as a wolf is.
    pub fn narrowing(&self, i: usize) -> f64 {
        self.narrowing[i % 12]
    }

    /// The size of fifth `i` in cents.
    pub fn fifth(&self, i: usize) -> f64 {
        PURE_FIFTH - self.narrowing(i)
    }

    /// The pitch class `pc` above C, in cents.
    pub fn offset(&self, pc: usize) -> f64 {
        self.offsets[pc % 12]
    }

    /// How far `pc` sits from its equal tempered place, in cents, with C
    /// unchanged.
    pub fn deviation(&self, pc: usize) -> f64 {
        self.offset(pc) - 100.0 * (pc % 12) as f64
    }

    /// The same deviation measured with A unchanged, as most tuning tables
    /// and electronic tuners show it.
    pub fn deviation_from_a(&self, pc: usize) -> f64 {
        self.deviation(pc) - self.deviation(9)
    }

    /// The size in cents of the interval of `semitones` (1 to 11) from
    /// pitch class `pc` upwards.
    pub fn interval(&self, pc: usize, semitones: usize) -> f64 {
        let top = (pc + semitones) % 12;
        (self.offset(top) - self.offset(pc)).rem_euclid(1200.0)
    }

    /// The frequency of `note` with `a'` tuned to `a4` hertz.
    pub fn frequency(&self, note: Note, a4: f64) -> f64 {
        let pc = note.pitch_class();
        let cents = f64::from(note.midi() - 69) * 100.0 + self.deviation_from_a(pc);
        a4 * 2f64.powf(cents / 1200.0)
    }
}
