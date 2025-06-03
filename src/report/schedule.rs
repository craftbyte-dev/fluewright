//! Pipe schedules as aligned text.

use super::stoplist::tuning_line;
use super::Out;
use crate::mixture::{Mixture, MixtureError};
use crate::rank::{PipeSpec, RankError, Tuning};
use crate::spec::{Division, Organ, Stop};
use crate::voicing::Speech;

const HEADER: &str = "key        Hz   length  diameter   mouth  cut-up   flue  ising      HT";

fn pipe_line(out: &mut Out, p: &PipeSpec, extra: &str) {
    let speech = match p.speech() {
        Speech::Normal => String::new(),
        other => format!("  {other}"),
    };
    out.line(format_args!(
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
    ));
}

/// The schedule of one rank stop.
pub fn rank_schedule(organ: &Organ, division: &Division, stop: &Stop) -> Result<String, RankError> {
    let tuning = &organ.tuning;
    let pipes = organ.pipes(division, stop)?;
    let mut out = Out::default();
    out.line(format_args!(
        "{}, {} {} ({}, {})",
        division.name, stop.name, stop.rank.footage, stop.rank.construction, stop.rank.scale
    ));
    out.line(format_args!("{}", tuning_line(tuning)));
    if let Some((from, source)) = organ.source(stop) {
        out.line(format_args!(
            "pipes of {}, {} {}",
            from.name, source.name, source.rank.footage
        ));
    }
    let borrowers: Vec<String> = organ
        .borrowers(division, stop)
        .map(|(d, s)| format!("{}, {} {}", d.name, s.name, s.rank.footage))
        .collect();
    if !borrowers.is_empty() {
        out.line(format_args!(
            "extended to {} for {}",
            organ.extent(division, stop),
            borrowers.join("; ")
        ));
    }
    out.blank();
    out.line(format_args!("{HEADER}"));
    for p in &pipes {
        pipe_line(&mut out, p, "");
    }
    Ok(out.finish())
}

/// The schedule of a mixture, with the footage each pipe stands at.
pub fn mixture_schedule(
    division: &Division,
    mixture: &Mixture,
    tuning: &Tuning,
) -> Result<String, MixtureError> {
    let pipes = mixture.pipes(&division.compass, tuning, division.wind)?;
    let mut out = Out::default();
    // Most mixtures are named with their rank count already.
    let label = mixture.ranks_label();
    let name = if mixture.name.ends_with(&label) {
        mixture.name.clone()
    } else {
        format!("{} {label}", mixture.name)
    };
    out.line(format_args!(
        "{}, {name} ({})",
        division.name, mixture.scale
    ));
    out.line(format_args!("{}", tuning_line(tuning)));
    out.blank();
    for s in &mixture.sections {
        out.line(format_args!("  {s}"));
    }
    out.blank();
    out.line(format_args!("{HEADER}  row  footage"));
    for p in &pipes {
        let extra = format!("  {:>3}  {}", p.row + 1, p.footage);
        pipe_line(&mut out, &p.pipe, &extra);
    }
    Ok(out.finish())
}
