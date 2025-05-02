//! Beat rates, the numbers a tuner counts while setting a temperament.
//!
//! Two pipes a near-pure interval apart beat at the difference between
//! the partials they share: the third partial of the lower note of a
//! fifth against the second of the upper. A temperament is set in one
//! octave, the bearing, by counting those beats against a watch, and the
//! rest of the organ is tuned from it by pure octaves.

use std::fmt;

use crate::pitch::Note;
use crate::temperament::Temperament;

/// The just intervals whose beats are counted, by size in semitones.
pub fn pure_ratio(semitones: i32) -> Option<(u32, u32)> {
    match semitones {
        3 => Some((6, 5)),
        4 => Some((5, 4)),
        5 => Some((4, 3)),
        7 => Some((3, 2)),
        8 => Some((8, 5)),
        9 => Some((5, 3)),
        12 => Some((2, 1)),
        _ => None,
    }
}

/// The name a tuner gives an interval of this many semitones.
pub fn interval_name(semitones: i32) -> &'static str {
    match semitones {
        3 => "minor third",
        4 => "major third",
        5 => "fourth",
        7 => "fifth",
        8 => "minor sixth",
        9 => "major sixth",
        12 => "octave",
        _ => "interval",
    }
}

/// Two notes sounded together, as tuned.
#[derive(Debug, Clone, PartialEq)]
pub struct Interval {
    pub lower: Note,
    pub upper: Note,
    pub lower_hz: f64,
    pub upper_hz: f64,
    /// The tempered size in cents.
    pub cents: f64,
    /// How far it is from pure, in cents; positive when wide.
    pub from_pure: f64,
    /// Beats a second, positive when the interval is wide and negative
    /// when it is narrow.
    pub beats: f64,
}

impl Interval {
    /// The interval from `lower` up to `upper` in `t` with `a'` at `a4`,
    /// or `None` if it is not one whose beats can be counted.
    pub fn new(t: &Temperament, a4: f64, lower: Note, upper: Note) -> Option<Interval> {
        let semitones = upper.interval_from(lower);
        let (p, q) = pure_ratio(semitones)?;
        let lower_hz = t.frequency(lower, a4);
        let upper_hz = t.frequency(upper, a4);
        let cents = 1200.0 * (upper_hz / lower_hz).log2();
        let pure = 1200.0 * (f64::from(p) / f64::from(q)).log2();
        Some(Interval {
            lower,
            upper,
            lower_hz,
            upper_hz,
            cents,
            from_pure: cents - pure,
            beats: f64::from(q) * upper_hz - f64::from(p) * lower_hz,
        })
    }

    pub fn semitones(&self) -> i32 {
        self.upper.interval_from(self.lower)
    }

    pub fn name(&self) -> &'static str {
        interval_name(self.semitones())
    }

    /// Whether the beats are too slow to count: under one in ten
    /// seconds a tuner calls the interval pure.
    pub fn is_pure(&self) -> bool {
        self.beats.abs() < 0.1
    }
}

impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lower = self.lower.to_string();
        let upper = self.upper.to_string();
        let feel = if self.is_pure() {
            "pure".to_string()
        } else if self.beats < 0.0 {
            format!("{:.2} narrow", -self.beats)
        } else {
            format!("{:.2} wide", self.beats)
        };
        // Round before printing so a pure interval does not show as -0.00.
        let from_pure = (self.from_pure * 100.0).round() / 100.0 + 0.0;
        write!(
            f,
            "{lower:<5} {upper:<5} {:<12} {from_pure:+7.2}c  {feel}",
            self.name()
        )
    }
}

/// The sequence of fifths and fourths a tuner sets the bearing with,
/// staying inside the octave from `low` up to the octave above it.
///
/// The walk starts on the C in that octave and goes round the circle;
/// where the next fifth up would leave the octave the next note is
/// reached by a fourth down instead. Twelve intervals bring it back to C.
pub fn bearing(t: &Temperament, a4: f64, low: Note) -> Vec<Interval> {
    let top = low.midi() + 12;
    let start = low.midi() + (12 - low.pitch_class() as i32) % 12;
    let mut at = start;
    let mut steps = Vec::with_capacity(12);
    for _ in 0..12 {
        let up = at + 7;
        let (lower, upper, next) = if up <= top {
            (at, up, up)
        } else {
            (at - 5, at, at - 5)
        };
        let lower = Note::from_midi(lower).expect("bearing stays in range");
        let upper = Note::from_midi(upper).expect("bearing stays in range");
        steps.push(Interval::new(t, a4, lower, upper).expect("fifths and fourths beat"));
        at = next;
    }
    steps
}

/// The major third on each of the twelve keys from `low` upwards, the
/// check a tuner plays to hear that the thirds grow smoothly.
pub fn thirds(t: &Temperament, a4: f64, low: Note) -> Vec<Interval> {
    Note::range(low, low.transpose(11).expect("an octave fits"))
        .filter_map(|n| Interval::new(t, a4, n, n.transpose(4)?))
        .collect()
}
