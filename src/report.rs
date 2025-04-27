//! Plain text reports: the stop list and the pipe schedules a workshop
//! works from.

use std::fmt::Write;

use crate::mixture::{Mixture, MixtureError};
use crate::rank::{PipeSpec, RankError, Tuning};
use crate::scale::Scale;
use crate::spec::{Division, Organ, Stop};
use crate::temperament::{Temperament, NAMES};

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
            let pipes = s.compass.len();
            total += pipes;
            let short = if s.compass == d.compass {
                String::new()
            } else {
                format!(" ({})", s.compass)
            };
            writeln!(
                out,
                "  {:<20} {:>7}  {:<8} {:<22} {:>4} pipes{short}",
                s.name,
                s.rank.footage.to_string(),
                s.rank.construction,
                scale_label(&s.rank.scale),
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

const HEADER: &str = "key        Hz   length  diameter   mouth  cut-up      HT";

fn pipe_line(out: &mut String, p: &PipeSpec, extra: &str) {
    writeln!(
        out,
        "{:<6} {:>8.2} {:>8.1} {:>9.1} {:>7.1} {:>7.1} {:>+7.1}{extra}",
        p.key.to_string(),
        p.hz,
        p.length,
        p.diameter,
        p.mouth_width,
        p.cut_up,
        p.half_tones
    )
    .unwrap();
}

/// The schedule of one rank stop.
pub fn rank_schedule(
    division: &Division,
    stop: &Stop,
    tuning: &Tuning,
) -> Result<String, RankError> {
    let pipes = stop.rank.schedule(&stop.compass, tuning)?;
    let mut out = String::new();
    writeln!(
        out,
        "{}, {} {} ({}, {})",
        division.name, stop.name, stop.rank.footage, stop.rank.construction, stop.rank.scale
    )
    .unwrap();
    writeln!(out, "{}", tuning_line(tuning)).unwrap();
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
    let pipes = mixture.pipes(&division.compass, tuning)?;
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
