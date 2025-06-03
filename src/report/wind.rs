//! Wind consumption and the blower.

use super::Out;
use crate::spec::Organ;

/// How many keys a player holds down when the blower is sized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub manual: usize,
    pub pedal: usize,
}

impl Default for Chord {
    /// Ten notes on each manual and two in the pedal.
    fn default() -> Chord {
        Chord {
            manual: 10,
            pedal: 2,
        }
    }
}

/// The margin a blower is sized with over the chord it must feed.
pub const BLOWER_MARGIN: f64 = 1.25;

/// The wind every stop uses, held as a chord on its lowest keys where a
/// demand is greatest, and the blower that would feed the full organ.
pub fn wind(organ: &Organ, chord: Chord) -> Result<String, String> {
    let mut out = Out::default();
    out.line(format_args!("Wind for {}", organ.name));
    out.line(format_args!(
        "chords of {} notes on the manuals and {} in the pedal",
        chord.manual, chord.pedal
    ));
    let mut total = 0.0;
    let mut highest = None;
    for d in &organ.divisions {
        let notes = if d.name.eq_ignore_ascii_case("pedal") {
            chord.pedal
        } else {
            chord.manual
        };
        out.blank();
        out.line(format_args!("{}  {}", d.name, d.wind));
        out.line(format_args!(
            "  {:<22} {:>12} {:>12}",
            "", "every pipe", "chord"
        ));
        let mut division = 0.0;
        for s in d.stops.iter().filter(|s| !s.is_borrowed()) {
            let pipes = organ
                .pipes(d, s)
                .map_err(|e| format!("{}, {}: {e}", d.name, s.name))?;
            let all: f64 = pipes.iter().map(|p| p.flow).sum();
            let held: f64 = pipes.iter().take(notes).map(|p| p.flow).sum();
            division += held;
            out.line(format_args!(
                "  {:<22} {:>8.0} l/m {:>8.0} l/m",
                s.name, all, held
            ));
        }
        for m in &d.mixtures {
            let pipes = m
                .pipes(&d.compass, &organ.tuning, d.wind)
                .map_err(|e| format!("{}, {}: {e}", d.name, m.name))?;
            let all: f64 = pipes.iter().map(|p| p.pipe.flow).sum();
            let last = d.compass.low.transpose(notes as i32 - 1);
            let held: f64 = pipes
                .iter()
                .filter(|p| last.is_some_and(|l| p.pipe.key <= l))
                .map(|p| p.pipe.flow)
                .sum();
            division += held;
            out.line(format_args!(
                "  {:<22} {:>8.0} l/m {:>8.0} l/m",
                m.name, all, held
            ));
        }
        out.line(format_args!(
            "  {:<22} {:>12} {:>8.0} l/m",
            "division", "", division
        ));
        total += division;
        if highest.is_none_or(|h| d.wind > h) {
            highest = Some(d.wind);
        }
    }
    out.blank();
    let blower = total * BLOWER_MARGIN / 1000.0;
    let pressure = highest.map_or(String::from("-"), |p| p.to_string());
    out.line(format_args!("blower: {blower:.1} m3/min at {pressure}, a quarter over the full organ chord of {:.1} m3/min",
        total / 1000.0));
    Ok(out.finish())
}
