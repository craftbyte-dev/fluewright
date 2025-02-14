//! Stop footage, the nominal length of the bottom C pipe of a rank.
//!
//! An 8 foot rank sounds at the pitch of the keys, a 4 foot an octave
//! higher and a 16 foot an octave lower. Mutations sound at a harmonic of
//! the 8 foot: the 2 2/3 foot quint at the third, the 1 3/5 foot tierce at
//! the fifth. Footage is kept as an exact fraction so that a 1 1/7 foot
//! septième is the seventh harmonic and not something close to it.

use std::fmt;
use std::str::FromStr;

/// A positive fraction in lowest terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ratio {
    num: u32,
    den: u32,
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Ratio {
    /// The fraction `num/den`, or `None` when either part is zero.
    pub fn new(num: u32, den: u32) -> Option<Ratio> {
        if num == 0 || den == 0 {
            return None;
        }
        let g = gcd(num, den);
        Some(Ratio {
            num: num / g,
            den: den / g,
        })
    }

    pub fn num(self) -> u32 {
        self.num
    }

    pub fn den(self) -> u32 {
        self.den
    }

    pub fn as_f64(self) -> f64 {
        f64::from(self.num) / f64::from(self.den)
    }

    /// The reciprocal.
    pub fn recip(self) -> Ratio {
        Ratio {
            num: self.den,
            den: self.num,
        }
    }

    /// The product, or `None` if it no longer fits.
    pub fn checked_mul(self, other: Ratio) -> Option<Ratio> {
        let g1 = gcd(self.num, other.den);
        let g2 = gcd(other.num, self.den);
        let num = (self.num / g1).checked_mul(other.num / g2)?;
        let den = (self.den / g2).checked_mul(other.den / g1)?;
        Ratio::new(num, den)
    }

    /// The odd part of the numerator and denominator together: 1 for any
    /// power of two, 3 for a fifth or fourth, 5 for a third.
    fn odd_parts(self) -> (u32, u32) {
        (
            self.num >> self.num.trailing_zeros(),
            self.den >> self.den.trailing_zeros(),
        )
    }
}

impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

/// What a rank adds to the 8 foot, by the harmonic it sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An octave of the 8 foot: 32, 16, 8, 4, 2, 1 foot and so on.
    Unison,
    /// A third harmonic and its octaves: 5 1/3, 2 2/3, 1 1/3, 2/3 foot.
    Quint,
    /// A fifth harmonic and its octaves: 3 1/5, 1 3/5, 4/5 foot.
    Tierce,
    /// A seventh harmonic and its octaves: 2 2/7, 1 1/7, 4/7 foot.
    Septime,
    /// A ninth harmonic and its octaves: 8/9 foot, the none.
    None,
    /// Anything else.
    Other,
}

/// A stop's footage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Footage(Ratio);

/// The longest footage accepted, the 64 foot of the very largest organs.
pub const LONGEST: u32 = 64;

impl Footage {
    /// The footage `num/den` feet.
    pub fn new(num: u32, den: u32) -> Result<Footage, ParseFootageError> {
        let r = Ratio::new(num, den).ok_or(ParseFootageError::Zero)?;
        if r.as_f64() > f64::from(LONGEST) {
            return Err(ParseFootageError::TooLong(r.to_string()));
        }
        Ok(Footage(r))
    }

    pub fn feet(self) -> Ratio {
        self.0
    }

    /// How many times the 8 foot frequency this rank sounds at: 2 for a
    /// 4 foot, 3 for a 2 2/3, 1/2 for a 16 foot.
    pub fn harmonic(self) -> Ratio {
        Ratio::new(8, 1)
            .and_then(|eight| eight.checked_mul(self.0.recip()))
            .expect("footage is never zero")
    }

    /// The interval above the 8 foot in semitones, fractional for the
    /// mutations: 19.02 for the quint.
    pub fn semitones(self) -> f64 {
        12.0 * self.harmonic().as_f64().log2()
    }

    /// The nearest whole number of semitones above the 8 foot, which is
    /// the key whose 8 foot pipe this rank's pipe stands in for.
    pub fn key_offset(self) -> i32 {
        self.semitones().round() as i32
    }

    pub fn kind(self) -> Kind {
        match self.harmonic().odd_parts() {
            (1, 1) => Kind::Unison,
            (3, 1) | (1, 3) => Kind::Quint,
            (5, 1) | (1, 5) => Kind::Tierce,
            (7, 1) | (1, 7) => Kind::Septime,
            (9, 1) => Kind::None,
            _ => Kind::Other,
        }
    }
}

impl fmt::Display for Footage {
    /// The way a stop knob is engraved: `8'`, `2 2/3'`, `2/3'`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (num, den) = (self.0.num, self.0.den);
        let whole = num / den;
        let rest = num % den;
        let text = match (whole, rest) {
            (w, 0) => format!("{w}'"),
            (0, r) => format!("{r}/{den}'"),
            (w, r) => format!("{w} {r}/{den}'"),
        };
        f.pad(&text)
    }
}

/// Why a footage could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseFootageError {
    Empty,
    Zero,
    TooLong(String),
    Malformed(String),
}

impl fmt::Display for ParseFootageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseFootageError::Empty => write!(f, "empty footage"),
            ParseFootageError::Zero => write!(f, "a footage cannot be zero"),
            ParseFootageError::TooLong(s) => {
                write!(f, "{s} feet is longer than the {LONGEST} foot limit")
            }
            ParseFootageError::Malformed(s) => write!(
                f,
                "cannot read {s:?} as a footage; write it like 8', 2 2/3' or 1-3/5'"
            ),
        }
    }
}

impl std::error::Error for ParseFootageError {}

impl FromStr for Footage {
    type Err = ParseFootageError;

    /// Reads `8'`, `8`, `8 ft`, `2 2/3'`, `2-2/3'` or `2/3'`. Decimals are
    /// refused: nobody engraves 2.667 and it is not the quint.
    fn from_str(text: &str) -> Result<Footage, ParseFootageError> {
        let s = text.trim();
        if s.is_empty() {
            return Err(ParseFootageError::Empty);
        }
        let bad = || ParseFootageError::Malformed(s.to_string());
        let body = s
            .strip_suffix("ft")
            .or_else(|| s.strip_suffix('\''))
            .or_else(|| s.strip_suffix('\u{2032}'))
            .unwrap_or(s)
            .trim_end();
        let number = |t: &str| -> Result<u32, ParseFootageError> {
            if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
                return Err(bad());
            }
            t.parse().map_err(|_| bad())
        };
        let (whole, fraction) = match body.split_once([' ', '-']) {
            Some((w, f)) => (number(w.trim())?, Some(f.trim())),
            None if body.contains('/') => (0, Some(body)),
            None => (number(body)?, None),
        };
        let (num, den) = match fraction {
            None => (whole, 1),
            Some(f) => {
                let (n, d) = f.split_once('/').ok_or_else(bad)?;
                let (n, d) = (number(n)?, number(d)?);
                if d == 0 || (whole > 0 && n >= d) {
                    return Err(bad());
                }
                let num = whole.checked_mul(d).and_then(|w| w.checked_add(n));
                (num.ok_or_else(bad)?, d)
            }
        };
        Footage::new(num, den)
    }
}
