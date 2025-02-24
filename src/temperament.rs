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

/// The narrowing of one fifth as a tuner writes it.
///
/// `1/4 PC` and `1/6 SC` are parts of the Pythagorean and syntonic
/// commas, `-1/12 PC` widens instead, `schisma` is the schisma, `pure`
/// or `0` leaves the fifth pure, `3.5c` is plain cents and `rest` takes
/// what the other eleven leave over.
pub fn parse_fifth(text: &str) -> Result<Option<f64>, ParseFifthError> {
    let s = text.trim();
    let bad = || ParseFifthError(s.to_string());
    let lower = s.to_ascii_lowercase();
    match lower.as_str() {
        "rest" | "wolf" => return Ok(None),
        "pure" | "0" => return Ok(Some(0.0)),
        "schisma" | "sch" => return Ok(Some(SCHISMA)),
        "-schisma" => return Ok(Some(-SCHISMA)),
        _ => {}
    }
    let (fraction, comma) = match lower.rsplit_once(' ') {
        Some((f, "pc")) => (f, Comma::Pythagorean),
        Some((f, "sc")) => (f, Comma::Syntonic),
        _ => {
            let cents = lower.strip_suffix('c').ok_or_else(bad)?;
            let v: f64 = cents.trim().parse().map_err(|_| bad())?;
            return if v.is_finite() && v.abs() < 100.0 {
                Ok(Some(v))
            } else {
                Err(bad())
            };
        }
    };
    let (num, den) = fraction.trim().split_once('/').ok_or_else(bad)?;
    let num: i32 = num.trim().parse().map_err(|_| bad())?;
    let den: i32 = den.trim().parse().map_err(|_| bad())?;
    if den <= 0 || num.abs() > den {
        return Err(bad());
    }
    Ok(Some(comma.part(num, den)))
}

/// A fifth that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseFifthError(pub String);

impl fmt::Display for ParseFifthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot read {:?} as a fifth; write 1/4 PC, 1/6 SC, schisma, pure, 2.5c or rest",
            self.0
        )
    }
}

impl std::error::Error for ParseFifthError {}

/// The temperaments known by name, in the order they are listed.
pub const NAMES: [&str; 9] = [
    "equal",
    "pythagorean",
    "quarter-comma meantone",
    "sixth-comma meantone",
    "werckmeister iii",
    "kirnberger iii",
    "vallotti",
    "young ii",
    "kellner",
];

/// The fifths of each named well temperament, round the circle from C to
/// G. Each is listed by where its narrowing falls; every other fifth is
/// pure.
fn well_tempered(key: &str) -> Option<[Option<f64>; 12]> {
    let quarter_pc = Comma::Pythagorean.part(1, 4);
    let sixth_pc = Comma::Pythagorean.part(1, 6);
    let mut fifths = [Some(0.0); 12];
    match key {
        // C-G, G-D, D-A and B-F sharp each a quarter of the comma.
        "werckmeister iii" => {
            for i in [0, 1, 2, 5] {
                fifths[i] = Some(quarter_pc);
            }
        }
        // C-G to A-E a quarter syntonic comma, so C-E is pure, and F
        // sharp to C sharp the schisma that is left.
        "kirnberger iii" => {
            for f in fifths.iter_mut().take(4) {
                *f = Some(Comma::Syntonic.part(1, 4));
            }
            fifths[6] = Some(SCHISMA);
        }
        // F-C to E-B a sixth of the comma each.
        "vallotti" => {
            for i in [11, 0, 1, 2, 3, 4] {
                fifths[i] = Some(sixth_pc);
            }
        }
        // C-G to B-F sharp a sixth each: Vallotti a fifth higher.
        "young ii" => {
            for f in fifths.iter_mut().take(6) {
                *f = Some(sixth_pc);
            }
        }
        // Kellner's reading of Bach: C-G to A-E and B-F sharp a fifth
        // of the comma each.
        "kellner" => {
            for i in [0, 1, 2, 3, 5] {
                fifths[i] = Some(Comma::Pythagorean.part(1, 5));
            }
        }
        _ => return None,
    }
    Some(fifths)
}

impl Temperament {
    /// The temperament with this name. Case, spaces, hyphens and the
    /// usual short forms are forgiven: `Werckmeister III`, `werckmeister3`,
    /// `wm3`, `1/4 meantone`, `et`.
    pub fn named(name: &str) -> Option<Temperament> {
        let key = canonical(name)?;
        match key {
            "equal" => Some(Temperament::equal()),
            "pythagorean" => Some(Temperament::pythagorean()),
            "quarter-comma meantone" => Some(Temperament::meantone(4)),
            "sixth-comma meantone" => Some(Temperament::meantone(6)),
            _ => {
                let fifths = well_tempered(key)?;
                let t = Temperament::from_fifths(key, fifths).ok()?;
                Some(t)
            }
        }
    }

    /// A temperament from twelve fifths written as [`parse_fifth`] reads
    /// them, starting from C to G.
    pub fn from_written(name: &str, fifths: &[&str]) -> Result<Temperament, WrittenError> {
        if fifths.len() != 12 {
            return Err(WrittenError::Count(fifths.len()));
        }
        let mut parsed = [None; 12];
        for (slot, text) in parsed.iter_mut().zip(fifths) {
            *slot = parse_fifth(text).map_err(WrittenError::Fifth)?;
        }
        Temperament::from_fifths(name, parsed).map_err(WrittenError::Circle)
    }
}

fn canonical(name: &str) -> Option<&'static str> {
    let squashed: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '/')
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let key = match squashed.as_str() {
        "equal" | "et" | "12tet" | "equaltemperament" => "equal",
        "pythagorean" | "pyth" => "pythagorean",
        "meantone" | "quartercommameantone" | "1/4meantone" | "1/4commameantone" => {
            "quarter-comma meantone"
        }
        "sixthcommameantone" | "1/6meantone" | "1/6commameantone" | "silbermann" => {
            "sixth-comma meantone"
        }
        "werckmeisteriii" | "werckmeister3" | "wm3" | "werckmeister" => "werckmeister iii",
        "kirnbergeriii" | "kirnberger3" | "kb3" | "kirnberger" => "kirnberger iii",
        "vallotti" | "valotti" => "vallotti",
        "youngii" | "young2" | "young" => "young ii",
        "kellner" | "bachkellner" => "kellner",
        _ => return None,
    };
    Some(key)
}

/// Why a written temperament is not one.
#[derive(Debug, Clone, PartialEq)]
pub enum WrittenError {
    Count(usize),
    Fifth(ParseFifthError),
    Circle(TemperamentError),
}

impl fmt::Display for WrittenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WrittenError::Count(n) => write!(f, "a temperament has 12 fifths, not {n}"),
            WrittenError::Fifth(e) => e.fmt(f),
            WrittenError::Circle(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for WrittenError {}
