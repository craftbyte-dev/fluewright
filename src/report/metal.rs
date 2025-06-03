//! Pipe metal by stop.

use super::Out;
use crate::rank::PipeSpec;
use crate::spec::Organ;

/// The pipe metal for every stop with pipes of its own.
pub fn metal(organ: &Organ) -> Result<String, String> {
    let mut out = Out::default();
    out.line(format_args!("Pipe metal for {}", organ.name));
    let (mut area, mut weight) = (0.0, 0.0);
    for d in &organ.divisions {
        out.blank();
        out.line(format_args!("{}", d.name));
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
            out.line(format_args!(
                "  {name:<22} {alloy:<10} {count:>4} pipes {a:>7.2} m2 {w:>8.1} kg"
            ));
        }
    }
    out.blank();
    out.line(format_args!(
        "{area:.2} m2 of sheet, {weight:.1} kg of metal"
    ));
    Ok(out.finish())
}
