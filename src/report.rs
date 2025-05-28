//! Plain text reports: the stop list and the pipe schedules a workshop
//! works from.

use std::fmt::Write;

use crate::beats::{bearing, thirds};
use crate::mixture::{Mixture, MixtureError};
use crate::pitch::Note;
use crate::rank::{PipeSpec, RankError, Tuning};
use crate::scale::Scale;
use crate::spec::{Division, Organ, Stop};
use crate::temperament::{Temperament, NAMES};
use crate::voicing::Speech;

/// A scale short enough for a stop list column.
pub fn scale_label(scale: &Scale) -> String {
    match scale {
        Scale::Table(points) => format!("table of {}", points.len()),
        other => other.to_string(),
    }
}

/// The tuning line under an organ's name.
pub fn tuning_line(tuning: &Tuning) -> String {
    let mutations = match tuning.mutations {
        crate::rank::Mutations::Pure => "pure",
        crate::rank::Mutations::Tempered => "tempered",
    };
    format!(
        "a' = {} Hz at {} degrees, {}, mutations {mutations}",
        tuning.a4,
        tuning.celsius,
        tuning.temperament.name()
    )
}

/// The stop list with every rank's pipe count.
pub fn stoplist(organ: &Organ) -> String {
    let mut out = String::new();
    writeln!(out, "{}", organ.name).unwrap();
    if let Some(builder) = &organ.builder {
        writeln!(out, "{builder}").unwrap();
    }
    writeln!(out, "{}", tuning_line(&organ.tuning)).unwrap();
    let mut total = 0;
    for d in &organ.divisions {
        writeln!(out).unwrap();
        writeln!(out, "{}  {}  {}", d.name, d.compass, d.wind).unwrap();
        for s in &d.stops {
            let pipes = organ.pipe_count(d, s);
            total += pipes;
            let extent = organ.extent(d, s);
            let short = if let Some(b) = &s.borrow {
                if b.division.eq_ignore_ascii_case(&d.name) {
                    format!(" from {}", b.stop)
                } else {
                    format!(" from {}, {}", b.division, b.stop)
                }
            } else if extent == d.compass {
                String::new()
            } else {
                format!(" ({extent})")
            };
            // A borrowed stop is made like its source and has no scale of
            // its own to show.
            let (construction, scale) = match organ.source(s) {
                Some((_, source)) => (source.rank.construction, String::new()),
                None => (s.rank.construction, scale_label(&s.rank.scale)),
            };
            writeln!(
                out,
                "  {:<20} {:>7}  {:<8} {:<22} {:>4} pipes{short}",
                s.name,
                s.rank.footage.to_string(),
                construction,
                scale,
                pipes
            )
            .unwrap();
        }
        for m in &d.mixtures {
            let pipes = m.pipe_count(&d.compass);
            total += pipes;
            writeln!(
                out,
                "  {:<20} {:>7}  {:<8} {:<22} {:>4} pipes",
                m.name,
                m.ranks_label(),
                "open",
                scale_label(&m.scale),
                pipes
            )
            .unwrap();
        }
    }
    writeln!(out).unwrap();
    writeln!(out, "{total} pipes").unwrap();
    out
}

const HEADER: &str = "key        Hz   length  diameter   mouth  cut-up   flue  ising      HT";

fn pipe_line(out: &mut String, p: &PipeSpec, extra: &str) {
    let speech = match p.speech() {
        Speech::Normal => String::new(),
        other => format!("  {other}"),
    };
    writeln!(
        out,
        "{:<6} {:>8.2} {:>8.1} {:>9.1} {:>7.1} {:>7.1} {:>6.2} {:>6.2} {:>+7.1}{extra}{speech}",
        p.key.to_string(),
        p.hz,
        p.length,
        p.diameter,
        p.mouth_width,
        p.cut_up,
        p.flue,
        p.ising,
        p.half_tones
    )
    .unwrap();
}

/// The schedule of one rank stop.
pub fn rank_schedule(organ: &Organ, division: &Division, stop: &Stop) -> Result<String, RankError> {
    let tuning = &organ.tuning;
    let pipes = organ.pipes(division, stop)?;
    let mut out = String::new();
    writeln!(
        out,
        "{}, {} {} ({}, {})",
        division.name, stop.name, stop.rank.footage, stop.rank.construction, stop.rank.scale
    )
    .unwrap();
    writeln!(out, "{}", tuning_line(tuning)).unwrap();
    if let Some((from, source)) = organ.source(stop) {
        writeln!(
            out,
            "pipes of {}, {} {}",
            from.name, source.name, source.rank.footage
        )
        .unwrap();
    }
    let borrowers: Vec<String> = organ
        .borrowers(division, stop)
        .map(|(d, s)| format!("{}, {} {}", d.name, s.name, s.rank.footage))
        .collect();
    if !borrowers.is_empty() {
        writeln!(
            out,
            "extended to {} for {}",
            organ.extent(division, stop),
            borrowers.join("; ")
        )
        .unwrap();
    }
    writeln!(out).unwrap();
    writeln!(out, "{HEADER}").unwrap();
    for p in &pipes {
        pipe_line(&mut out, p, "");
    }
    Ok(out)
}

/// The schedule of a mixture, with the footage each pipe stands at.
pub fn mixture_schedule(
    division: &Division,
    mixture: &Mixture,
    tuning: &Tuning,
) -> Result<String, MixtureError> {
    let pipes = mixture.pipes(&division.compass, tuning, division.wind)?;
    let mut out = String::new();
    // Most mixtures are named with their rank count already.
    let label = mixture.ranks_label();
    let name = if mixture.name.ends_with(&label) {
        mixture.name.clone()
    } else {
        format!("{} {label}", mixture.name)
    };
    writeln!(out, "{}, {name} ({})", division.name, mixture.scale).unwrap();
    writeln!(out, "{}", tuning_line(tuning)).unwrap();
    writeln!(out).unwrap();
    for s in &mixture.sections {
        writeln!(out, "  {s}").unwrap();
    }
    writeln!(out).unwrap();
    writeln!(out, "{HEADER}  row  footage").unwrap();
    for p in &pipes {
        let extra = format!("  {:>3}  {}", p.row + 1, p.footage);
        pipe_line(&mut out, &p.pipe, &extra);
    }
    Ok(out)
}

/// Every named temperament with its deviations from equal, C unchanged.
pub fn temperaments() -> String {
    let mut out = String::new();
    write!(out, "{:<24}", "").unwrap();
    for name in crate::pitch::PITCH_CLASSES {
        write!(out, "{name:>6}").unwrap();
    }
    writeln!(out).unwrap();
    for name in NAMES {
        let t = Temperament::named(name).expect("listed names resolve");
        write!(out, "{name:<24}").unwrap();
        for pc in 0..12 {
            // Round first so that a hair below zero does not print as -0.0.
            let tenths = (t.deviation(pc) * 10.0).round() / 10.0 + 0.0;
            write!(out, "{tenths:>6.1}").unwrap();
        }
        writeln!(out).unwrap();
    }
    out
}

/// A tuning card: the bearing octave note by note, the order to set it
/// in with the beats to count, and the thirds to check it by.
pub fn tuning_card(t: &Temperament, a4: f64, low: Note) -> String {
    let mut out = String::new();
    writeln!(out, "{}, a' = {a4} Hz, bearing from {low}", t.name()).unwrap();
    writeln!(out).unwrap();
    writeln!(out, "note        Hz  from equal  from A").unwrap();
    for n in Note::range(low, low.transpose(12).expect("an octave above the bearing")) {
        let pc = n.pitch_class();
        let tidy = |c: f64| (c * 10.0).round() / 10.0 + 0.0;
        writeln!(
            out,
            "{:<6} {:>8.3} {:>+10.1}c {:>+6.1}c",
            n.to_string(),
            t.frequency(n, a4),
            tidy(t.deviation(pc)),
            tidy(t.deviation_from_a(pc))
        )
        .unwrap();
    }
    writeln!(out).unwrap();
    writeln!(out, "bearing").unwrap();
    for (i, step) in bearing(t, a4, low).iter().enumerate() {
        writeln!(out, "{:>3}  {step}", i + 1).unwrap();
    }
    writeln!(out).unwrap();
    writeln!(out, "check thirds").unwrap();
    for third in thirds(t, a4, low) {
        writeln!(out, "     {third}").unwrap();
    }
    out
}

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
    let mut out = String::new();
    writeln!(out, "Wind for {}", organ.name).unwrap();
    writeln!(
        out,
        "chords of {} notes on the manuals and {} in the pedal",
        chord.manual, chord.pedal
    )
    .unwrap();
    let mut total = 0.0;
    let mut highest = None;
    for d in &organ.divisions {
        let notes = if d.name.eq_ignore_ascii_case("pedal") {
            chord.pedal
        } else {
            chord.manual
        };
        writeln!(out).unwrap();
        writeln!(out, "{}  {}", d.name, d.wind).unwrap();
        writeln!(out, "  {:<22} {:>12} {:>12}", "", "every pipe", "chord").unwrap();
        let mut division = 0.0;
        for s in d.stops.iter().filter(|s| !s.is_borrowed()) {
            let pipes = organ
                .pipes(d, s)
                .map_err(|e| format!("{}, {}: {e}", d.name, s.name))?;
            let all: f64 = pipes.iter().map(|p| p.flow).sum();
            let held: f64 = pipes.iter().take(notes).map(|p| p.flow).sum();
            division += held;
            writeln!(out, "  {:<22} {:>8.0} l/m {:>8.0} l/m", s.name, all, held).unwrap();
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
            writeln!(out, "  {:<22} {:>8.0} l/m {:>8.0} l/m", m.name, all, held).unwrap();
        }
        writeln!(out, "  {:<22} {:>12} {:>8.0} l/m", "division", "", division).unwrap();
        total += division;
        if highest.is_none_or(|h| d.wind > h) {
            highest = Some(d.wind);
        }
    }
    writeln!(out).unwrap();
    let blower = total * BLOWER_MARGIN / 1000.0;
    let pressure = highest.map_or(String::from("-"), |p| p.to_string());
    writeln!(
        out,
        "blower: {blower:.1} m3/min at {pressure}, a quarter over the full organ chord of {:.1} m3/min",
        total / 1000.0
    )
    .unwrap();
    Ok(out)
}

/// The pipe metal for every stop with pipes of its own.
pub fn metal(organ: &Organ) -> Result<String, String> {
    let mut out = String::new();
    writeln!(out, "Pipe metal for {}", organ.name).unwrap();
    let (mut area, mut weight) = (0.0, 0.0);
    for d in &organ.divisions {
        writeln!(out).unwrap();
        writeln!(out, "{}", d.name).unwrap();
        let mut rows: Vec<(String, String, usize, f64, f64)> = Vec::new();
        for s in d.stops.iter().filter(|s| !s.is_borrowed()) {
            let pipes = organ
                .pipes(d, s)
                .map_err(|e| format!("{}, {}: {e}", d.name, s.name))?;
            let (a, w) = s.making.total(&pipes);
            rows.push((
                s.name.clone(),
                s.making.alloy.to_string(),
                pipes.len(),
                a,
                w,
            ));
        }
        for m in &d.mixtures {
            let pipes: Vec<PipeSpec> = m
                .pipes(&d.compass, &organ.tuning, d.wind)
                .map_err(|e| format!("{}, {}: {e}", d.name, m.name))?
                .into_iter()
                .map(|p| p.pipe)
                .collect();
            let (a, w) = m.making.total(&pipes);
            rows.push((
                m.name.clone(),
                m.making.alloy.to_string(),
                pipes.len(),
                a,
                w,
            ));
        }
        for (name, alloy, count, a, w) in rows {
            area += a;
            weight += w;
            writeln!(
                out,
                "  {name:<22} {alloy:<10} {count:>4} pipes {a:>7.2} m2 {w:>8.1} kg"
            )
            .unwrap();
        }
    }
    writeln!(out).unwrap();
    writeln!(out, "{area:.2} m2 of sheet, {weight:.1} kg of metal").unwrap();
    Ok(out)
}
