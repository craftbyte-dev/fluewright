//! The stop list.

use super::Out;
use crate::rank::{Mutations, Tuning};
use crate::scale::Scale;
use crate::spec::Organ;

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
        Mutations::Pure => "pure",
        Mutations::Tempered => "tempered",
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
    let mut out = Out::default();
    out.line(format_args!("{}", organ.name));
    if let Some(builder) = &organ.builder {
        out.line(format_args!("{builder}"));
    }
    out.line(format_args!("{}", tuning_line(&organ.tuning)));
    let mut total = 0;
    for d in &organ.divisions {
        out.blank();
        out.line(format_args!("{}  {}  {}", d.name, d.compass, d.wind));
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
            out.line(format_args!(
                "  {:<20} {:>7}  {:<8} {:<22} {:>4} pipes{short}",
                s.name,
                s.rank.footage.to_string(),
                construction,
                scale,
                pipes
            ));
        }
        for m in &d.mixtures {
            let pipes = m.pipe_count(&d.compass);
            total += pipes;
            out.line(format_args!(
                "  {:<20} {:>7}  {:<8} {:<22} {:>4} pipes",
                m.name,
                m.ranks_label(),
                "open",
                scale_label(&m.scale),
                pipes
            ));
        }
    }
    out.blank();
    out.line(format_args!("{total} pipes"));
    out.finish()
}
