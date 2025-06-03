//! The temperament table and the tuning card.

use super::Out;
use crate::beats::{bearing, thirds};
use crate::pitch::Note;
use crate::temperament::{Temperament, NAMES};

/// Every named temperament with its deviations from equal, C unchanged.
pub fn temperaments() -> String {
    let mut out = Out::default();
    out.text(format_args!("{:<24}", ""));
    for name in crate::pitch::PITCH_CLASSES {
        out.text(format_args!("{name:>6}"));
    }
    out.blank();
    for name in NAMES {
        let t = Temperament::named(name).expect("listed names resolve");
        out.text(format_args!("{name:<24}"));
        for pc in 0..12 {
            // Round first so that a hair below zero does not print as -0.0.
            let tenths = (t.deviation(pc) * 10.0).round() / 10.0 + 0.0;
            out.text(format_args!("{tenths:>6.1}"));
        }
        out.blank();
    }
    out.finish()
}

/// A tuning card: the bearing octave note by note, the order to set it
/// in with the beats to count, and the thirds to check it by.
pub fn tuning_card(t: &Temperament, a4: f64, low: Note) -> String {
    let mut out = Out::default();
    out.line(format_args!(
        "{}, a' = {a4} Hz, bearing from {low}",
        t.name()
    ));
    out.blank();
    out.line(format_args!("note        Hz  from equal  from A"));
    for n in Note::range(low, low.transpose(12).expect("an octave above the bearing")) {
        let pc = n.pitch_class();
        let tidy = |c: f64| (c * 10.0).round() / 10.0 + 0.0;
        out.line(format_args!(
            "{:<6} {:>8.3} {:>+10.1}c {:>+6.1}c",
            n.to_string(),
            t.frequency(n, a4),
            tidy(t.deviation(pc)),
            tidy(t.deviation_from_a(pc))
        ));
    }
    out.blank();
    out.line(format_args!("bearing"));
    for (i, step) in bearing(t, a4, low).iter().enumerate() {
        out.line(format_args!("{:>3}  {step}", i + 1));
    }
    out.blank();
    out.line(format_args!("check thirds"));
    for third in thirds(t, a4, low) {
        out.line(format_args!("     {third}"));
    }
    out.finish()
}
